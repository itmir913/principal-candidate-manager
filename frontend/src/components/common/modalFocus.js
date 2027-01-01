/**
 * 모달의 초점 관리. 배경 요소에 `v-modal-focus` 를 단다.
 *
 * - 열리면 `[data-autofocus]` 로 초점을 옮긴다(없으면 옮기지 않는다 — 여는 쪽이 직접 옮긴다)
 * - Tab 은 맨 위 모달 안에서만 돈다
 * - 닫히면 열기 전에 초점이 있던 곳으로 돌려놓는다. Enter·Esc 로 닫혔으면 그 키를 뗀 뒤에
 *   돌린다. 누른 채로 돌리면 그 keyup 이 입력칸에 떨어져 `@keyup.enter` 저장이 다시 실행되고
 *   `@keyup.esc` 취소가 입력값을 버린다. 그 keyup 을 못 받은 것으로 보이면(창이 초점을 잃거나
 *   새 키가 눌리면) 복귀를 버린다 — 남겨 두면 나중의 키 입력 때 초점을 빼앗는다
 *
 * Esc·Enter 는 건드리지 않는다.
 */
const FOCUSABLE = [
  'a[href]', 'button:not([disabled])', 'input:not([disabled]):not([type="hidden"])',
  'select:not([disabled])', 'textarea:not([disabled])', '[tabindex]:not([tabindex="-1"])',
].join(',')

const stack = []

// 모달을 닫는 키의 keydown 까지 봐야 하므로 모달이 열리기 전부터 듣는다.
// 창이 초점을 잃으면 keyup 이 오지 않을 수 있어 그때는 잊는다
let heldKey = null
document.addEventListener('keydown', e => { heldKey = e.key }, true)
document.addEventListener('keyup', e => { if (e.key === heldKey) heldKey = null }, true)
window.addEventListener('blur', () => { heldKey = null })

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
    const restore = () => {
      // 그 사이 다른 모달이 열렸으면 거기서 초점을 빼앗지 않는다
      const top = stack[stack.length - 1]
      if (opener?.isConnected && (!top || top.contains(opener))) opener.focus()
    }
    const key = heldKey
    if (key !== 'Enter' && key !== 'Escape') return restore()
    const cancel = () => {
      document.removeEventListener('keyup', onKeyup, true)
      document.removeEventListener('keydown', onNextKeydown, true)
      window.removeEventListener('blur', cancel)
    }
    const onKeyup = e => {
      if (e.key !== key) return
      cancel()
      // capture 단계라 이 keyup 의 대상은 이미 정해졌다. 지금 옮겨도 입력칸에는 가지 않는다
      restore()
    }
    const onNextKeydown = e => { if (!e.repeat) cancel() }
    document.addEventListener('keyup', onKeyup, true)
    document.addEventListener('keydown', onNextKeydown, true)
    window.addEventListener('blur', cancel)
  },
}
