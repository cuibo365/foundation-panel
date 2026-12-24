/**
 * 控制端 / 被控端设置页共享的串流配置逻辑。
 *
 * 「串流管理」拆成两个菜单页（streaming-controller / streaming-host），但底层
 * 还是同一份 StreamingConfig（`<exe 同级>\data\data.json`），所以两个页面都
 * 加载**完整**配置、只编辑自己那部分字段、保存时整包写回——谁都不会冲掉
 * 对方的字段。
 *
 * 保存策略：文本框在失焦且值有变化时触发（原生 change 事件），开关 / 下拉
 * 等离散控件选中即触发；不监听输入过程。初始水合不落盘（hydrated 门闩）。
 */
import { computed, onMounted, ref } from 'vue'
import { useToast } from 'primevue'
import { getStreamingConfig, saveStreamingConfig, type StreamingConfig } from '~/composables/backend'

export function useStreamingSettings() {
  const toast = useToast()

  const form = ref<StreamingConfig>({
    moonlight_dir: '',
    moonlight_display_mode: 'windowed',
    moonlight_resolution: '1920x1080',
    moonlight_fps: 60,
    moonlight_bitrate: 0,
    moonlight_hdr: 'off',
    moonlight_absolute_mouse: true,
  })

  /** 显示模式选项（对应 moonlight-qt `-display-mode`）。 */
  const displayModeOptions = [
    { label: '全屏', value: 'fullscreen' },
    { label: '无边框窗口', value: 'borderless' },
    { label: '窗口化', value: 'windowed' },
  ]

  /** 分辨率选项（对应 `-resolution <宽>x<高>`，默认 1080p；「自定义」见下方约束）。 */
  const resolutionOptions = [
    { label: '1280 × 720', value: '1280x720' },
    { label: '1920 × 1080', value: '1920x1080' },
    { label: '2560 × 1440', value: '2560x1440' },
    { label: '3840 × 2160', value: '3840x2160' },
    { label: '自定义', value: 'custom' },
  ]
  /** 自定义分辨率的宽高范围，与 Moonlight 设置界面一致（SettingsView.qml 392/421 行）。 */
  const RES_DIM_MIN = 256
  const RES_DIM_MAX = 8192

  /** 帧率选项（对应 `-fps`，默认 60；「自定义」见下方约束）。 */
  const fpsOptions = [
    { label: '30', value: 30 },
    { label: '60', value: 60 },
    { label: '120', value: 120 },
    { label: '自定义', value: 'custom' },
  ]
  /**
   * 自定义帧率范围：直接钳到 moonlight-qt CLI 的支持区间（10-480），
   * 避免 CLI 对超范围值打 stderr 告警。
   */
  const FPS_MIN = 10
  const FPS_MAX = 480

  /**
   * 复刻 moonlight-qt `StreamingPreferences::getDefaultBitrate` 的推荐码率算法
   * （streamingpreferences.cpp:367，YUV 4:2:0 口径；本项目不暴露 yuv444 选项）。
   * 分辨率系数表线性插值 × 帧率系数（≤60fps 线性、>60fps 平方根缓增），取整 ×1000。
   */
  function recommendBitrate(width: number, height: number, fps: number): number {
    const resTable = [
      { pixels: 640 * 360, factor: 1 },
      { pixels: 854 * 480, factor: 2 },
      { pixels: 1280 * 720, factor: 5 },
      { pixels: 1920 * 1080, factor: 10 },
      { pixels: 2560 * 1440, factor: 20 },
      { pixels: 3840 * 2160, factor: 40 },
    ]
    const frameRateFactor = (fps <= 60 ? fps : Math.sqrt(fps / 60) * 60) / 30
    const pixels = width * height
    let resolutionFactor = resTable[0].factor
    if (pixels >= resTable[resTable.length - 1].pixels) {
      resolutionFactor = resTable[resTable.length - 1].factor
    }
    else if (pixels > resTable[0].pixels) {
      for (let i = 1; i < resTable.length; i++) {
        if (pixels === resTable[i].pixels) {
          resolutionFactor = resTable[i].factor
          break
        }
        if (pixels < resTable[i].pixels) {
          const prev = resTable[i - 1]
          resolutionFactor
            = ((pixels - prev.pixels) / (resTable[i].pixels - prev.pixels))
              * (resTable[i].factor - prev.factor) + prev.factor
          break
        }
      }
    }
    return Math.round(resolutionFactor * frameRateFactor) * 1000
  }

  /**
   * 码率 UI 展示口径：界面用 Mbps（与 Moonlight GUI 一致），
   * 存储/CLI 仍是 Kbps（moonlight-qt 的 `-bitrate` 单位）。
   */
  const bitrateMbps = computed({
    get: () => form.value.moonlight_bitrate / 1000,
    set: (value: number | null) => {
      form.value.moonlight_bitrate = Math.round((value || 0) * 1000)
    },
  })

  /** 按当前分辨率与帧率实时计算的推荐码率（Kbps）。 */
  const recommendedBitrate = computed(() => {
    const [w, h] = form.value.moonlight_resolution.split('x').map(v => Number.parseInt(v, 10))
    if (!w || !h || !form.value.moonlight_fps) {
      return 0
    }
    return recommendBitrate(w, h, form.value.moonlight_fps)
  })

  /** 把码率回填为当前推荐值（分辨率/帧率变化时自动调用，同 Moonlight 行为）。 */
  function fillRecommendedBitrate() {
    const rec = recommendedBitrate.value
    if (rec > 0) {
      form.value.moonlight_bitrate = rec
    }
  }

  /** 「使用默认」按钮：回填推荐码率并立即落盘。 */
  function applyDefaultBitrate() {
    fillRecommendedBitrate()
    void persistNow()
  }

  /* ---- 分辨率 / 帧率的「自定义」模式（对齐 Moonlight：点「自定义」弹对话框输入） ---- */

  const resPresetValues = resolutionOptions.map(o => o.value)
  const fpsPresetValues = fpsOptions.map(o => o.value)

  /**
   * 自定义对话框状态。注意 Select 的视图值从存储值反推（在预设集内=预设，否则
   * 显示「自定义」），所以选「自定义」时不写存储值，只开对话框，确定后才落盘——
   * 否则存储值还是预设，下拉项会被 computed 弹回，输入框永远不出现。
   */
  const customDialog = ref<null | 'resolution' | 'fps'>(null)
  const dialogDims = ref({ w: 1920, h: 1080 })
  const dialogFps = ref(60)

  const dialogVisible = computed({
    get: () => customDialog.value !== null,
    set: (v: boolean) => {
      if (!v) {
        customDialog.value = null
      }
    },
  })

  const dialogValid = computed(() => {
    if (!customDialog.value) {
      return false
    }
    if (customDialog.value === 'resolution') {
      const { w, h } = dialogDims.value
      return w >= RES_DIM_MIN && w <= RES_DIM_MAX && h >= RES_DIM_MIN && h <= RES_DIM_MAX
    }
    return dialogFps.value >= FPS_MIN && dialogFps.value <= FPS_MAX
  })

  function openCustomDialog(type: 'resolution' | 'fps') {
    if (type === 'resolution') {
      const [w, h] = form.value.moonlight_resolution.split('x').map(s => Number.parseInt(s, 10))
      dialogDims.value = { w: w || 1920, h: h || 1080 }
    }
    else {
      dialogFps.value = form.value.moonlight_fps || 60
    }
    customDialog.value = type
  }

  function confirmCustomDialog() {
    if (!dialogValid.value || !customDialog.value) {
      return
    }
    if (customDialog.value === 'resolution') {
      form.value.moonlight_resolution = `${dialogDims.value.w}x${dialogDims.value.h}`
    }
    else {
      form.value.moonlight_fps = Math.round(dialogFps.value)
    }
    fillRecommendedBitrate()
    void persistNow()
    customDialog.value = null
  }

  /** 下拉框视图值：当前存储值在预设集内=预设，否则显示「自定义」。 */
  const selectedResolution = computed({
    get: () => (resPresetValues.includes(form.value.moonlight_resolution)
      ? form.value.moonlight_resolution
      : 'custom'),
    set: (v) => {
      if (v === 'custom') {
        openCustomDialog('resolution')
      }
      else {
        form.value.moonlight_resolution = v
        fillRecommendedBitrate()
      }
    },
  })

  const selectedFps = computed({
    get: () => (fpsPresetValues.includes(form.value.moonlight_fps)
      ? form.value.moonlight_fps
      : 'custom'),
    set: (v) => {
      if (v === 'custom') {
        openCustomDialog('fps')
      }
      else {
        form.value.moonlight_fps = v
        fillRecommendedBitrate()
      }
    },
  })

  /** 帧率下拉视图：「自定义」项的标签带上当前实际值，如 360(自定义)。 */
  const fpsOptionsView = computed(() => fpsOptions.map((o) => {
    if (o.value === 'custom' && !fpsPresetValues.includes(form.value.moonlight_fps)) {
      return { ...o, label: `${form.value.moonlight_fps}(自定义)` }
    }
    return o
  }))

  /** HDR 开关的读写映射：底层存 `on`/`off`（兼容旧文件的遗留空串按 off 显示）。 */
  const hdrEnabled = computed({
    get: () => form.value.moonlight_hdr === 'on',
    set: (value: boolean) => {
      form.value.moonlight_hdr = value ? 'on' : 'off'
    },
  })

  const loading = ref(false)
  const saveState = ref<'' | 'saving' | 'saved' | 'error'>('')
  let hydrated = false

  async function persistNow() {
    if (!hydrated) {
      return
    }
    saveState.value = 'saving'
    try {
      await saveStreamingConfig({
        ...form.value,
        moonlight_dir: form.value.moonlight_dir.trim(),
        moonlight_resolution: form.value.moonlight_resolution.trim(),
        moonlight_bitrate: Math.max(0, Math.floor(form.value.moonlight_bitrate || 0)),
      })
      saveState.value = 'saved'
    }
    catch (e) {
      saveState.value = 'error'
      toast.add({ severity: 'error', summary: '保存失败', detail: String(e), life: 8000 })
    }
  }

  onMounted(async () => {
    loading.value = true
    try {
      // 合并式赋值：后端（旧 exe）缺字段时不冲掉上面的默认值。
      form.value = { ...form.value, ...(await getStreamingConfig()) }
      // 旧配置码率为 0（自动）时直接回填推荐值。
      if (!form.value.moonlight_bitrate) {
        fillRecommendedBitrate()
      }
      hydrated = true
    }
    catch (e) {
      toast.add({ severity: 'error', summary: '读取串流配置失败', detail: String(e), life: 8000 })
    }
    finally {
      loading.value = false
    }
  })

  return {
    form,
    loading,
    saveState,
    persistNow,
    displayModeOptions,
    resolutionOptions,
    fpsOptionsView,
    selectedResolution,
    selectedFps,
    bitrateMbps,
    recommendedBitrate,
    hdrEnabled,
    applyDefaultBitrate,
    dialogVisible,
    customDialog,
    dialogDims,
    dialogFps,
    dialogValid,
    confirmCustomDialog,
  }
}
