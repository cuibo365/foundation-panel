<script setup lang="ts">
/**
 * 被控端设置：整页就是 Sunshine 设置面板，没有其它内容。
 *
 * 走 svc 发现服务（127.0.0.1:48979）的「回环 Web UI」分支，而不是直连
 * Sunshine 的 Web 端口：直连是自签 HTTPS + X-Frame-Options DENY，子框架里
 * 证书错误连绕过入口都没有。回环分支由 svc 反代：
 *   - 静态页从盘上 sunshine\assets\web 原样服务（无 frame 限制头）；
 *   - /api/* 转发并注入 X-Sunshine-Local-Token（免登录）；
 *   - 纯 HTTP 回环，无证书问题。
 * 免登录的代价是 token 等同放行本机进程，但这些 API 本来就对本机开放。
 */
const UI_EMBED_URL = 'http://127.0.0.1:48979/'
</script>

<template>
  <div class="flex-1 min-h-0" style="background: var(--p-content-background)">
    <iframe
      name="easy-remote"
      :src="UI_EMBED_URL"
      class="w-full h-full"
      style="border: 0; display: block"
      title="Sunshine 设置"
    />
  </div>
</template>
