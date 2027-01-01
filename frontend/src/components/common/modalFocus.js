/**
 * 모달의 초점 관리. 배경 요소에 `v-modal-focus` 를 단다.
 *
 * - 열리면 `[data-autofocus]` 로 초점을 옮긴다(없으면 옮기지 않는다 — 여는 쪽이 직접 옮긴다)
 * - Tab 은 맨 위 모달 안에서만 돈다
 * - 닫히면 열기 전에 초점이 있던 곳으로 돌려놓는다
 *
 * Esc·Enter 는 건드리지 않는다.
 */
const FOCUSABLE = [
  'a[href]', 'button:not([disabled])', 'input:not([disabled]):not([type="hidden"])',
  'select:not([disabled])', 'textarea:not([disabled])', '[tabindex]:not([tabindex="-1"])',
].join(',')

const stack = []

function onKeydown(e) {
  if (e.key !== 'Tab') return
  const root = stack[stack.length - 1]
  if (!root) return
  const items = [...root.querySelectorAll(FOCUSABLE)]
  if (items.length === 0) { e.preventDefault(); return }
  const first = items[0]
  const last = items[items.length - 1]
  const current = document.activeElement
  if (!root.contains(current)) {
    e.preventDefault()
    ;(e.shiftKey ? last : first).focus()
  } else if (e.shiftKey && current === first) {
    e.preventDefault()
    last.focus()
  } else if (!e.shiftKey && current === last) {
    e.preventDefault()
    first.focus()
  }
}

export const vModalFocus = {
  mounted(el) {
    el.__opener = document.activeElement
    if (stack.length === 0) document.addEventListener('keydown', onKeydown, true)
    stack.push(el)
    el.querySelector('[data-autofocus]')?.focus()
  },
  beforeUnmount(el) {
    const i = stack.indexOf(el)
    if (i >= 0) stack.splice(i, 1)
    if (stack.length === 0) document.removeEventListener('keydown', onKeydown, true)
  },
  unmounted(el) {
    const opener = el.__opener
    if (opener?.isConnected) opener.focus()
  },
}
