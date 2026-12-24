<script setup lang="ts">
import { useRouter } from 'vue-router'
import { getLocalHostname } from '~/composables/backend'
import {
  applyDirectNetwork,
  directSessionReady,
  genUuid,
  loadDirectConfig,
  saveDirectConfig,
  type DirectConfig,
} from '~/composables/remote_client'

/**
 * 登录页（只有直连）。
 *
 * 客户端不再连注册表服务端，凭据就是 EasyTier 网络名/密钥：四个字段在本地
 * 拼成组网配置直接交给 core（见 remote_client.ts 的 applyDirectNetwork）。
 * 用户名/密码/虚拟 IP 都是「同一组客户端必须一致 / 互不相同」的约定值，
 * 靠提示文案约束，代码不做跨端校验（去中心化，没有裁判）。
 *
 * 双模式时代的东西已经拆掉：模式选择控件、顶部标题与副标题、
 * 标准模式（服务器地址 / 账号密码）的表单与提交逻辑。
 *
 * 登录模式在 `remote_client.ts` 里固定为 `direct`（不再持久化），本页不用再管它。
 */

const router = useRouter()

// --- 直连字段（全部必填） ---
const node = ref('')
const netName = ref('')
const netSecret = ref('')
const virtualIp = ref('')
const deviceName = ref('')

const busy = ref(false)
const error = ref('')
/** 本机主机名，作为「设备名」输入框的占位提示（留空时提交会用主机名）。 */
const localHostname = ref('')

/** IPv4 点分四段校验（直连虚拟 IP 用）。 */
function isIpv4(s: string) {
  return /^(25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)(\.(25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)){3}$/.test(s.trim())
}

/** 登录/恢复会话后的落地页：先看全貌再进详情，与侧边栏「全部设备」居首的顺序一致。
 * 直连的设备列表要等路由表轮询合成，这里更没有可查询的名册。 */
async function enterHome() {
  await router.replace('/')
}

/** 预填上次值：登出不清配置，改一个字段就能重新登录。
 * 密钥也在 data.json 里（2026-12-07 起），不再另找 localStorage。 */
async function prefillDirect() {
  const saved = await loadDirectConfig()
  if (saved) {
    node.value = saved.node
    netName.value = saved.network_name
    netSecret.value = saved.network_secret
    virtualIp.value = saved.virtual_ip
    deviceName.value = saved.device_name || ''
  }
}

onMounted(async () => {
  // 主机名只用于占位提示和提交兜底，取不到就用空串（下方提交仍有兜底分支）。
  try {
    localHostname.value = await getLocalHostname()
  }
  catch {
    // 后端命令缺失/调用失败时留空，不影响登录。
  }
  // 会话还有效（冷启动没走守卫重定向的场景）：直接进门。判据与路由守卫同源 ——
  // data.json 的 session_active + 配置字段齐全 + 密钥非空。
  if (await directSessionReady()) {
    await enterHome()
    return
  }
  await prefillDirect()
})

/**
 * 建网失败时把会话标记退回 false 并回登录页。
 *
 * 「配置齐全 + session_active」就等于已登录，登录失败还留着标记的话，
 * 下次启动会把它当有效会话放行到主界面 —— 又是一个「显示已登录、没有网络」。
 */
async function rollbackSession(cfg: DirectConfig) {
  try {
    await saveDirectConfig({ ...cfg, session_active: false })
  }
  catch {
    // 写盘失败也照样回登录页：内存里的 directConfig 已置 false。
  }
  await router.replace('/login')
}

async function submitDirect() {
  const trimmedNode = node.value.trim()
  const trimmedIp = virtualIp.value.trim()
  if (!trimmedNode) {
    error.value = '请填写共享节点地址'
    return
  }
  if (!/^[a-zA-Z][\w+.-]*:\/\//.test(trimmedNode)) {
    error.value = '节点地址要含协议，例如 tcp://1.2.3.4:11010'
    return
  }
  if (!netName.value.trim()) {
    error.value = '请填写用户名（网络名）'
    return
  }
  if (!netSecret.value) {
    error.value = '请填写密码（网络密钥）'
    return
  }
  if (!isIpv4(trimmedIp)) {
    error.value = '虚拟 IP 请填合法的 IPv4 地址，例如 10.126.126.5'
    return
  }

  // 设备名留空 → 用本机主机名。再兜一层：连主机名都取不到时退回配置里已有的值，
  // 仍为空才落空串（core 自己会取机器名，不会让 hostname 缺失导致建网失败）。
  const trimmedDeviceName = deviceName.value.trim()
  const resolvedDeviceName = trimmedDeviceName
    || localHostname.value
    || (await loadDirectConfig())?.device_name
    || ''
  const saved = await loadDirectConfig()
  const cfg: DirectConfig = {
    node: trimmedNode,
    network_name: netName.value.trim(),
    network_secret: netSecret.value,
    virtual_ip: trimmedIp,
    device_name: resolvedDeviceName,
    instance_id: saved?.instance_id || genUuid(),
    session_active: true,
  }

  busy.value = true
  try {
    // 先落盘再进门：配置、密钥、会话标记一次写完（同一份 data.json），
    // 不会出现「标记在、配置没了」。写完即等于「已登录」，所以建 TUN 那几秒
    // 路由守卫不会把人弹回登录页。
    await saveDirectConfig(cfg)
    netSecret.value = ''
    void enterHome()
    // 建 TUN 要几秒，不把按钮卡在 loading 上；失败由 applyDirectNetwork 弹 toast，
    // 这里负责把会话标记退回去——否则会留下「已登录、但没有网络」的假状态。
    void applyDirectNetwork(cfg).then((ok) => {
      if (!ok) {
        void rollbackSession(cfg)
      }
    })
  }
  finally {
    busy.value = false
  }
}

function submit() {
  if (busy.value) {
    return
  }
  error.value = ''
  submitDirect()
}
</script>

<template>
  <div class="login-root flex items-center justify-center">
    <div class="login-card flex flex-col gap-4">
      <!-- 设备名放第一行：先定本机在设备列表里的名字，再填组网凭据 -->
      <div class="flex flex-col gap-2">
        <label class="text-sm">设备名<span class="field-hint">（选填，留空使用本机主机名）</span></label>
        <InputText v-model="deviceName" :placeholder="localHostname || '本机主机名'"
          :disabled="busy" @keyup.enter="submit" />
        <span class="field-hint">对端设备列表里显示的名字。</span>
      </div>

      <div class="flex flex-col gap-2">
        <label class="text-sm">共享节点</label>
        <InputText v-model="node" placeholder="完整地址，例如 tcp://1.2.3.4:11010"
          :disabled="busy" @keyup.enter="submit" />
      </div>

      <div class="flex flex-col gap-2">
        <label class="text-sm">用户名<span class="field-hint">（即网络名，客户端之间必须保持一致）</span></label>
        <InputText v-model="netName" autocomplete="off" :disabled="busy" @keyup.enter="submit" />
      </div>

      <div class="flex flex-col gap-2">
        <label class="text-sm">密码<span class="field-hint">（即网络密钥，客户端之间必须保持一致）</span></label>
        <Password v-model="netSecret" :feedback="false" toggle-mask
          :disabled="busy" :input-style="{ width: '100%' }" @keyup.enter="submit" />
        <span class="field-hint">密码即入网凭证，请使用强密码。</span>
      </div>

      <div class="flex flex-col gap-2">
        <label class="text-sm">虚拟 IP<span class="field-hint">（必填，两台设备不能相同）</span></label>
        <InputText v-model="virtualIp" placeholder="例如 10.126.126.5"
          :disabled="busy" @keyup.enter="submit" />
        <span class="field-hint">各设备需在同一网段且互不相同；本机会记住上次填写的值。</span>
      </div>

      <Message v-if="error" severity="error" :closable="false">{{ error }}</Message>

      <Button label="连接" :loading="busy" class="w-full" @click="submit" />
    </div>
  </div>
</template>

<style scoped>
/* 布局层已经给了视口高度，这里撑满即可（100vh 会在有导航时溢出）。 */
.login-root {
  height: 100%;
  width: 100%;
  padding: 24px;
  overflow-y: auto;
}

.login-card {
  width: 100%;
  max-width: 420px;
  padding: 28px;
  border: 1px solid var(--p-content-border-color);
  border-radius: 12px;
  background: var(--p-content-background);
}

.field-hint {
  font-size: 12px;
  color: var(--p-text-muted-color);
}
</style>
