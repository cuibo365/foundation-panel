// 只扫描 easy-remote 页面目录（移植自 easy-remote-client，那里的模板用
// tailwind utility 类）。preflight 曾因 foundation-ui 承受不起全局 reset 而
// 关闭；2026-12-21 起 remote 窗口已完全移除 foundation-ui（见 sunshine-frame.js），
// 该理由消失，且全 panel 只有 remote/styles.css 用 @tailwind，preflight 只影响
// 这个窗口——现在与 client 一致开启。
/** @type {import('tailwindcss').Config} */
module.exports = {
  content: ['./src/renderer/remote/**/*.{vue,js,ts}'],
  theme: { extend: {} },
  plugins: [],
}
