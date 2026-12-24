// 仅服务于 src/renderer/remote/（easy-remote 页面，移植自 easy-remote-client）。
// tailwind utilities 只在这个目录的模板里出现。preflight 曾因 foundation-ui
// 承受不起全局 reset 而在 tailwind.config.cjs 里关闭；2026-12-21 remote 窗口
// 已完全移除 foundation-ui，preflight 重新开启，与 client 一致。
module.exports = {
  plugins: {
    tailwindcss: {},
    autoprefixer: {},
  },
}
