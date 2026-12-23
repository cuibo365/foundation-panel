<script setup lang="ts">
/**
 * panel 自身（Rust 进程）日志查看页。
 *
 * 数据源：后端 logger.rs 的内存环形缓冲（最多 10000 条），通过 `get_all_logs` 拉取。
 * 同时落盘在 `%LOCALAPPDATA%/Sunshine GUI/logs/panel.log`（5MB 滚动到 panel.1.log），
 * 跨启动的历史日志要直接打开那个文件看。
 *
 * 设计取舍：
 * - 纯手动刷新，不做轮询。10000 条日志全量拷贝进前端不是免费的，
 *   排查问题时点一下「刷新」就够了；真要盯着看，用户自己会点。
 * - 级别过滤默认全选，但 error/warn 用色块标出来，方便在长列表里扫。
 * - 关键字搜索匹配 message / target / file 三个字段，不区分大小写。
 * - 列表用等宽字体 + 横向不换行（pre-wrap），长日志不会把表格撑破。
 */

import { useToast } from 'primevue'
import MultiSelect from 'primevue/multiselect'
import { writeText } from '@tauri-apps/plugin-clipboard-manager'
import {
  clearPanelLogs,
  getDesktopSettings,
  getPanelLogs,
  saveDesktopSettings,
  type DesktopSettings,
  type PanelLogEntry,
} from '~/composables/backend'

const toast = useToast()

/** 全量日志（未过滤）。 */
const allLogs = ref<PanelLogEntry[]>([])
/** 是否正在拉取。 */
const loading = ref(false)
/** 关键字搜索。 */
const keyword = ref('')

/**
 * panel 当前的日志级别（desktop-settings.json 的 logLevel）。
 * 这是「后端实际输出的级别」，跟下面 selectedLevels 那个「前端列表过滤」是两码事：
 * - logLevel：控制 Rust 进程实际打多少日志到内存缓冲/文件。改了立刻生效（热更新）。
 * - selectedLevels：只是前端列表显示哪些级别，不影响后端。
 */
const backendLevel = ref<string>('info')
/** 缓存当前 desktop-settings 全量对象，save 时整体回写（不能只传 logLevel）。 */
let desktopSettingsCache: DesktopSettings | null = null
/** 是否正在保存级别。 */
const savingLevel = ref(false)

/** 级别过滤。默认全选。 */
const LEVELS = ['error', 'warn', 'info', 'debug', 'trace'] as const
type Level = (typeof LEVELS)[number]

/** 后端级别下拉的选项（Select 需要 {label, value} 结构）。 */
const backendLevelOptions = LEVELS.map(lv => ({ label: lv, value: lv }))
/** 前端列表过滤的选中级别（MultiSelect 多选下拉）。默认全空 = 不过滤 = 全部显示。 */
const selectedLevels = ref<string[]>([])

/** 过滤后的日志（计算属性，不额外存一份）。
 * 逻辑约定：一个都不选 = 不过滤 = 全部显示（配合 show-clear 清空即恢复全量）。 */
const filteredLogs = computed(() => {
  const kw = keyword.value.trim().toLowerCase()
  const noLevelFilter = selectedLevels.value.length === 0
  return allLogs.value.filter((entry) => {
    if (!noLevelFilter && !selectedLevels.value.includes(entry.level)) {
      return false
    }
    if (!kw) {
      return true
    }
    return (
      entry.message.toLowerCase().includes(kw)
      || (entry.target ?? '').toLowerCase().includes(kw)
      || (entry.file ?? '').toLowerCase().includes(kw)
    )
  })
})

/** 各级别当前命中条数（在过滤前算，下拉项里显示「error (3)」让用户心里有数）。 */
const levelCounts = computed(() => {
  const counts: Record<Level, number> = { error: 0, warn: 0, info: 0, debug: 0, trace: 0 }
  for (const entry of allLogs.value) {
    const lv = entry.level as Level
    if (lv in counts) {
      counts[lv]++
    }
  }
  return counts
})

/** 过滤下拉的选项：带各级别命中条数。 */
const filterOptions = computed(() =>
  LEVELS.map(lv => ({ label: `${lv} (${levelCounts.value[lv]})`, value: lv })),
)

/** 拉取日志。 */
async function refresh() {
  loading.value = true
  try {
    allLogs.value = await getPanelLogs()
  }
  catch (e) {
    toast.add({ severity: 'error', summary: '拉取日志失败', detail: String(e), life: 8000 })
  }
  finally {
    loading.value = false
  }
}

/**
 * 单条日志的位置字符串：`file:line` 或 `target` 或 `panel`。
 * 抽到函数里是因为模板插值里嵌反引号模板字符串会被 Vue 的 HTML tokenizer 误判
 * （"Unquoted attribute value cannot contain U+0060"）。
 */
function locOf(entry: PanelLogEntry): string {
  if (entry.file) {
    return entry.line ? `${entry.file}:${entry.line}` : entry.file
  }
  return entry.target ?? 'panel'
}

/** 行级别 class，同样避免模板里写反引号。 */
function rowClass(entry: PanelLogEntry): string {
  return `log-row level-${entry.level}`
}

/** 过滤下拉框的收起态文案：只有空（= 不过滤）显示「全部级别」，
 *  手动全选了五个就照实列出，不再特殊显示。 */
const filterLabel = computed(() => {
  if (selectedLevels.value.length === 0) {
    return '全部级别'
  }
  return selectedLevels.value.join(', ')
})

/** 清空日志。 */
async function clear() {
  try {
    await clearPanelLogs()
    allLogs.value = []
    toast.add({ severity: 'success', summary: '已清空', life: 2000 })
  }
  catch (e) {
    toast.add({ severity: 'error', summary: '清空失败', detail: String(e), life: 8000 })
  }
}

/** 复制当前过滤后的日志为纯文本（方便贴到 issue / 聊天里）。 */
async function copyFiltered() {
  if (filteredLogs.value.length === 0) {
    toast.add({ severity: 'warn', summary: '没有可复制的日志', life: 2000 })
    return
  }
  const text = filteredLogs.value
    .map((entry) => {
      const loc = entry.file ? `${entry.file}${entry.line ? `:${entry.line}` : ''}` : (entry.target ?? 'panel')
      return `[${entry.timestamp}] [${entry.level.toUpperCase()}] [${loc}] ${entry.message}`
    })
    .join('\n')
  try {
    await writeText(text)
    toast.add({
      severity: 'success',
      summary: '已复制',
      detail: `${filteredLogs.value.length} 条`,
      life: 2000,
    })
  }
  catch (e) {
    toast.add({ severity: 'error', summary: '复制失败', detail: String(e), life: 8000 })
  }
}

/** 首次进入页面自动拉一次，省得用户点。 */
onMounted(() => {
  void refresh()
  void loadBackendLevel()
})

/** 读出当前 desktop-settings，拿到后端日志级别。 */
async function loadBackendLevel() {
  try {
    desktopSettingsCache = await getDesktopSettings()
    backendLevel.value = desktopSettingsCache.logLevel || 'info'
  }
  catch (e) {
    toast.add({ severity: 'warn', summary: '读取日志级别失败', detail: String(e), life: 5000 })
  }
}

/**
 * 改后端日志级别：整对象回写 desktop-settings（只覆盖 logLevel 字段）。
 * 后端 save_desktop_settings 内部会调 logger::set_log_level 热更新内存级别，
 * 不需要重启 panel。
 */
async function changeBackendLevel(level: string) {
  if (!desktopSettingsCache) {
    toast.add({ severity: 'warn', summary: '设置未加载，无法保存', life: 3000 })
    return
  }
  savingLevel.value = true
  try {
    desktopSettingsCache = { ...desktopSettingsCache, logLevel: level }
    await saveDesktopSettings(desktopSettingsCache)
    backendLevel.value = level
    toast.add({ severity: 'success', summary: `日志级别已切到 ${level}`, life: 2000 })
  }
  catch (e) {
    toast.add({ severity: 'error', summary: '保存日志级别失败', detail: String(e), life: 8000 })
  }
  finally {
    savingLevel.value = false
  }
}
</script>

<template>
  <div class="logs-page flex flex-col">
    <!-- 工具条：级别 + 关键字 + 操作按钮 -->
    <div class="toolbar">

      <!-- 后端输出级别：控制 Rust 进程实际打多少日志，热更新立即生效 -->
      <div class="backend-level">
        <span class="hint">日志级别</span>
        <Select
          v-model="backendLevel"
          :options="backendLevelOptions"
          option-label="label"
          option-value="value"
          @update:model-value="changeBackendLevel"
          :disabled="savingLevel"
          size="small"
        />
      </div>

      <!-- 前端列表过滤：多选下拉，选中级别决定列表显示哪些行。
           一个都不选 = 不过滤（全部显示），所以不需要表头那个全选框。 -->
      <MultiSelect
        v-model="selectedLevels"
        :options="filterOptions"
        option-label="label"
        option-value="value"
        :max-selected-labels="0"
        :selected-items-label="filterLabel"
        :show-toggle-all="false"
        placeholder="级别过滤"
        class="filter-select"
        size="small"
        show-clear
      />

      <InputText
        v-model="keyword"
        placeholder="搜索消息 / 模块 / 文件…"
        class="keyword"
      />

      <div class="actions">
        <Button
          size="small"
          icon="pi pi-refresh"
          label="刷新"
          :loading="loading"
          @click="refresh"
        />
        <Button
          size="small"
          icon="pi pi-copy"
          label="复制"
          :disabled="filteredLogs.length === 0"
          @click="copyFiltered"
        />
        <Button
          size="small"
          icon="pi pi-trash"
          label="清空"
          severity="danger"
          text
          :disabled="allLogs.length === 0"
          @click="clear"
        />
      </div>
    </div>

    <!-- 日志列表 -->
    <div class="log-list">
      <div
        v-for="(entry, idx) in filteredLogs"
        :key="idx"
        :class="rowClass(entry)"
      >
        <span class="ts">{{ entry.timestamp }}</span>
        <span class="lv">{{ entry.level.toUpperCase() }}</span>
        <span class="loc">{{ locOf(entry) }}</span>
        <span class="msg">{{ entry.message }}</span>
      </div>

      <div v-if="filteredLogs.length === 0" class="empty">
        <i class="pi pi-inbox" />
        <span>
          {{ allLogs.length === 0 ? '暂无日志，点「刷新」拉取' : '没有匹配的日志' }}
        </span>
      </div>
    </div>

    <!-- 底部状态行 -->
    <div class="statusbar">
      <span>{{ filteredLogs.length }} / {{ allLogs.length }} 条</span>
    </div>
  </div>
</template>

<style scoped lang="postcss">
.logs-page {
  height: 100%;
  width: 100%;
  min-height: 0;
  padding: 0.75rem 1rem;
  gap: 0.5rem;
}

.toolbar {
  flex-shrink: 0;
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 0.5rem 0.75rem;
}

.backend-level {
  display: flex;
  align-items: center;
  gap: 0.4rem;
}

.backend-level .hint {
  font-size: 0.7rem;
  color: var(--p-text-muted-color);
  opacity: 0.8;
}

.filter-select {
  width: 130px;
}

.keyword {
  flex: 1;
  min-width: 200px;
}

.actions {
  display: flex;
  gap: 0.25rem;
  margin-left: auto;
}

.log-list {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  border: 1px solid var(--p-content-border-color);
  border-radius: 6px;
  background: var(--p-content-background);
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  font-size: 0.75rem;
  padding: 0.25rem 0;
}

.log-row {
  display: grid;
  grid-template-columns: 180px 60px 220px 1fr;
  gap: 0.5rem;
  padding: 0.1rem 0.5rem;
  align-items: baseline;
  line-height: 1.4;
}

.log-row:hover {
  background: var(--p-content-hover-background);
}

.log-row .ts {
  color: var(--p-text-muted-color);
  white-space: nowrap;
}

.log-row .lv {
  font-weight: 600;
  white-space: nowrap;
}

.log-row .loc {
  color: var(--p-text-muted-color);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.log-row .msg {
  white-space: pre-wrap;
  word-break: break-word;
  color: var(--p-text-color);
}

.log-row.level-error .lv { color: #ef4444; }
.log-row.level-warn .lv { color: #f59e0b; }
.log-row.level-info .lv { color: #3b82f6; }

.empty {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 0.5rem;
  padding: 3rem 1rem;
  color: var(--p-text-muted-color);
  font-family: inherit;
}

.statusbar {
  flex-shrink: 0;
  font-size: 0.7rem;
  color: var(--p-text-muted-color);
  text-align: right;
}
</style>
