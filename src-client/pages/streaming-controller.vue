<script setup lang="ts">
import { ref } from 'vue'
import { open } from '@tauri-apps/plugin-dialog'
import { useStreamingSettings } from '~/composables/streaming_settings'

/**
 * 控制端设置（Moonlight）：串流发起方的配置——Moonlight 路径与串流启动
 * 选项。Sunshine Web UI 账号已挪到被控端设置页（账号属于被控端自己的
 * Sunshine，控制端经对端发现服务自动获取）。落盘在 data/data.json。
 */
const {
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
  hdrEnabled,
  recommendedBitrate,
  applyDefaultBitrate,
  dialogVisible,
  customDialog,
  dialogDims,
  dialogFps,
  dialogValid,
  confirmCustomDialog,
} = useStreamingSettings()

// --- Moonlight 路径浏览 ---
// 打开系统文件选择器选 Moonlight.exe。字段语义兼容：Rust 侧
// resolve_moonlight_path 只认 exe 完整路径（指向目录会被判为无效）。
const browsingMoonlight = ref(false)

async function browseMoonlight() {
  if (browsingMoonlight.value)
    return
  browsingMoonlight.value = true
  try {
    const sel = await open({
      multiple: false,
      directory: false,
      title: '选择 Moonlight.exe',
      filters: [{ name: 'Moonlight.exe', extensions: ['exe'] }],
    })
    if (typeof sel === 'string' && sel) {
      form.value.moonlight_dir = sel
      persistNow()
    }
  }
  finally {
    browsingMoonlight.value = false
  }
}
</script>

<template>
  <div class="streaming-page flex-1 min-h-0 overflow-y-auto">
    <div class="mx-auto flex flex-col gap-5" style="max-width: 720px; padding: 20px">
      <div class="flex items-center gap-3">
        <h2 class="m-0" style="font-size: 16px; font-weight: 600">控制端设置（Moonlight）</h2>
        <div class="flex-1"></div>
        <span v-if="saveState === 'saving'" class="text-secondary" style="font-size: 12px">
          保存中…
        </span>
        <span v-else-if="saveState === 'saved'" class="text-secondary" style="font-size: 12px">
          已自动保存
        </span>
        <span v-else-if="saveState === 'error'" style="font-size: 12px; color: var(--p-red-500)">
          保存失败
        </span>
      </div>

      <!-- 2026-12-18 隐藏 Moonlight 路径设置：安装时自动填充，不再暴露给用户改。
           表单字段 moonlight_dir 与 browseMoonlight 保留（数据兼容），仅不渲染。 -->
      <Message v-if="false" severity="info" :closable="false">
        Moonlight 路径保存到程序目录下的 data/data.json。
        留空表示本机未安装 Moonlight（安装时未勾选），点「进入桌面」会提示无法串流；
        勾选安装时自动填为 Moonlight.exe 的完整路径。
        勾选安装时自动填为 Moonlight.exe 的完整路径；也可手动修改，点「浏览」从系统文件管理器选择。
      </Message>

      <div v-if="loading" class="text-secondary" style="font-size: 13px">读取中…</div>

      <section v-else class="form-card flex flex-col gap-4">
        <!-- 2026-12-18 隐藏：Moonlight 路径由安装器自动填，不再暴露（见上方注释） -->
        <div v-if="false" class="flex flex-col gap-2">
          <label for="moonlight-dir" class="flex items-center gap-1" style="font-size: 13px">
            Moonlight.exe 路径
            <i
              class="pi pi-info-circle param-help"
              v-tooltip.top="{ value: '配对与「进入桌面」都用它定位 Moonlight。<br>只认 Moonlight.exe 文件路径（指向目录判无效）。<br>留空 = 未安装（无法发起串流）；<br>安装时勾选 Moonlight 会自动填 exe 完整路径。', escape: false }"
            ></i>
          </label>
          <div class="flex gap-2">
            <InputText
              id="moonlight-dir"
              v-model="form.moonlight_dir"
              placeholder="例如 D:\apps\easy-remote-client\moonlight\Moonlight.exe"
              class="font-mono flex-1"
              @change="persistNow"
            />
            <Button
              label="浏览…"
              icon="pi pi-folder-open"
              severity="secondary"
              outlined
              :loading="browsingMoonlight"
              @click="browseMoonlight"
            />
          </div>
        </div>

        <div class="flex items-center gap-1">
          <span style="font-size: 13px; font-weight: 600">串流启动选项</span>
          <i
            class="pi pi-info-circle param-help"
            v-tooltip.top="{ value: '以命令行参数传给 Moonlight，<br>不改动 Moonlight 自身的配置文件。', escape: false }"
          ></i>
        </div>

        <div class="grid grid-cols-2 gap-x-4 gap-y-4">
          <div class="flex flex-col gap-2">
            <label for="moonlight-display-mode" class="flex items-center gap-1" style="font-size: 13px">
              显示模式
              <i
                class="pi pi-info-circle param-help"
                v-tooltip.top="{ value: '串流画面以全屏、无边框窗口还是窗口化运行。<br>串流过程中可按 Ctrl+Alt+Shift+X 随时切换窗口 / 全屏。', escape: false }"
              ></i>
            </label>
            <Select
              input-id="moonlight-display-mode"
              v-model="form.moonlight_display_mode"
              :options="displayModeOptions"
              option-value="value"
              option-label="label"
              :allow-empty="false"
              class="w-full"
              @change="persistNow"
            />
          </div>

          <div class="flex flex-col gap-2">
            <label for="moonlight-absolute-mouse" class="flex items-center gap-1" style="font-size: 13px">
              远程桌面鼠标优化
              <i
                class="pi pi-info-circle param-help"
                v-tooltip.top="{ value: '绝对坐标鼠标、无加速，适合远程桌面操作；关闭则回到游戏优化模式。<br>串流过程中可按 Ctrl+Alt+Shift+M 临时切换。', escape: false }"
              ></i>
            </label>
            <div class="h-10 flex items-center">
              <ToggleSwitch
                input-id="moonlight-absolute-mouse"
                v-model="form.moonlight_absolute_mouse"
                @change="persistNow"
              />
            </div>
          </div>

          <div class="flex flex-col gap-2">
            <label for="moonlight-resolution" class="flex items-center gap-1" style="font-size: 13px">
              分辨率
              <i
                class="pi pi-info-circle param-help"
                v-tooltip.top="{ value: '串流画面分辨率，默认 1920 × 1080。<br>选「自定义」可输入任意宽高（256-8192，同 Moonlight）。', escape: false }"
              ></i>
            </label>
            <Select
              input-id="moonlight-resolution"
              v-model="selectedResolution"
              :options="resolutionOptions"
              option-value="value"
              option-label="label"
              :allow-empty="false"
              class="w-full"
              @change="persistNow"
            />
          </div>

          <div class="flex flex-col gap-2">
            <label for="moonlight-fps" class="flex items-center gap-1" style="font-size: 13px">
              帧率
              <i
                class="pi pi-info-circle param-help"
                v-tooltip.top="{ value: '串流帧率，默认 60。<br>选「自定义」可输入 10-480 的任意值（moonlight-qt 支持区间）。', escape: false }"
              ></i>
            </label>
            <Select
              input-id="moonlight-fps"
              v-model="selectedFps"
              :options="fpsOptionsView"
              option-value="value"
              option-label="label"
              :allow-empty="false"
              class="w-full"
              @change="persistNow"
            />
          </div>

          <div class="flex flex-col gap-2">
            <div class="flex items-center gap-1">
              <label for="moonlight-bitrate" class="flex items-center gap-1" style="font-size: 13px">
                码率（Mbps）
                <i
                  class="pi pi-info-circle param-help"
                  v-tooltip.top="{ value: '视频码率（moonlight-qt 支持 0.5-500 Mbps）。<br>切换分辨率 / 帧率时按 Moonlight 默认算法自动回填推荐值；<br>手动改过后会出现「使用默认」按钮，点它一键还原。', escape: false }"
                ></i>
              </label>
              <Button
                v-if="recommendedBitrate > 0 && form.moonlight_bitrate !== recommendedBitrate"
                :label="`使用默认 (${(recommendedBitrate / 1000).toLocaleString()} Mbps)`"
                size="small"
                text
                severity="secondary"
                class="ml-auto"
                @click="applyDefaultBitrate"
              />
            </div>
            <InputNumber
              input-id="moonlight-bitrate"
              v-model="bitrateMbps"
              :min="0"
              :max="500"
              :min-fraction-digits="0"
              :max-fraction-digits="2"
              placeholder="0 表示使用推荐值"
              class="w-full"
              @change="persistNow"
            />
          </div>

          <div class="flex flex-col gap-2">
            <label for="moonlight-hdr" class="flex items-center gap-1" style="font-size: 13px">
              HDR
              <i
                class="pi pi-info-circle param-help"
                v-tooltip.top="{ value: '开启后串流启用 HDR 输出，关闭则为普通 SDR。<br>需要被控端显示器、Sunshine 与客户端硬件均支持才生效。', escape: false }"
              ></i>
            </label>
            <div class="h-10 flex items-center">
              <ToggleSwitch
                input-id="moonlight-hdr"
                v-model="hdrEnabled"
                @change="persistNow"
              />
            </div>
          </div>
        </div>
      </section>

      <!-- 自定义分辨率 / 帧率对话框（对齐 Moonlight 的交互） -->
      <Dialog
        v-model:visible="dialogVisible"
        modal
        :header="customDialog === 'resolution' ? '自定义分辨率' : '自定义帧率'"
        :style="{ width: '360px' }"
      >
        <div v-if="customDialog === 'resolution'" class="flex items-center gap-2">
          <InputNumber
            v-model="dialogDims.w"
            :min="256"
            :max="8192"
            :use-grouping="false"
            placeholder="宽（256-8192）"
            class="w-full"
          />
          <span class="text-secondary" style="font-size: 13px">×</span>
          <InputNumber
            v-model="dialogDims.h"
            :min="256"
            :max="8192"
            :use-grouping="false"
            placeholder="高（256-8192）"
            class="w-full"
          />
        </div>
        <div v-else class="flex flex-col gap-2">
          <InputNumber
            v-model="dialogFps"
            :min="10"
            :max="480"
            :use-grouping="false"
            placeholder="帧率（10-480）"
            class="w-full"
          />
          <small class="text-secondary" style="font-size: 12px">
            范围 10-480，最大 480 帧
          </small>
        </div>
        <template #footer>
          <Button label="取消" severity="secondary" text @click="dialogVisible = false" />
          <Button label="确定" :disabled="!dialogValid" @click="confirmCustomDialog" />
        </template>
      </Dialog>
    </div>
  </div>
</template>

<style scoped>
.form-card {
  padding: 16px;
  border: 1px solid var(--p-content-border-color);
  border-radius: 8px;
  background: var(--p-content-background);
}

/* 参数说明 ？ 角标：灰色小图标，悬停显示提示。 */
.param-help {
  color: var(--p-text-muted-color);
  font-size: 12px;
  cursor: help;
}
</style>
