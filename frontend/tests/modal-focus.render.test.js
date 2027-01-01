// @vitest-environment jsdom
/**
 * 모달 초점 — 열면 모달 안으로, Tab 은 안에서만, 닫으면 열기 전 자리로.
 * 파일 가져오기 입력이 키보드에서 빠지지 않는지도 함께 본다.
 *
 * jsdom 은 Tab 의 기본 초점 이동을 하지 않는다. 그래서 가두기는 **끝에서 반대쪽 끝으로
 * 넘기는 것**과 **밖에 있던 초점을 끌어오는 것**만 본다.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest'
import { mount } from '@vue/test-utils'
import { h, withDirectives } from 'vue'
import { vModalFocus } from '../src/components/common/modalFocus.js'
import { createPinia, setActivePinia } from 'pinia'
import { settle } from './settle.js'
import DialogHost from '../src/components/common/DialogHost.vue'
import { dialog, dialogState, settleDialog } from '../src/components/common/dialog.js'
import ClassesTab from '../src/components/admin/ClassesTab.vue'

vi.mock('axios', () => ({
  default: {
    get: vi.fn(async () => ({ data: [] })),
    post: vi.fn(async () => ({ data: {} })),
    put: vi.fn(async () => ({ data: {} })),
    delete: vi.fn(async () => ({ data: {} })),
    interceptors: { request: { use: vi.fn() }, response: { use: vi.fn() } },
  },
}))

const button = (label) =>
  [...document.body.querySelectorAll('button')].find(b => b.textContent.trim() === label)
const tab = async (shiftKey = false) => {
  document.activeElement.dispatchEvent(
    new KeyboardEvent('keydown', { key: 'Tab', shiftKey, bubbles: true, cancelable: true }))
  await settle()
}

describe('모달 초점', () => {
  let opener, wrapper
  beforeEach(() => {
    setActivePinia(createPinia())
    opener = document.createElement('button')
    opener.textContent = '여는 단추'
    document.body.appendChild(opener)
    opener.focus()
    wrapper = mount(DialogHost, { attachTo: document.body })
  })
  afterEach(async () => {
    if (dialogState.open) settleDialog(false)
    await settle()
    wrapper.unmount()
    document.body.innerHTML = ''
  })

  it('닫으면 열기 전 자리로 돌아간다', async () => {
    dialog.confirm({ title: 'A', message: 'B' })
    await settle()
    expect(document.activeElement).toBe(button('취소'))
    button('취소').click()
    await settle()
    expect(document.activeElement).toBe(opener)
  })

  it('Esc 로 닫는 keyup 이 입력칸의 취소를 부르지 않는다', async () => {
    const input = document.createElement('input')
    let cancels = 0
    input.addEventListener('keyup', e => { if (e.key === 'Escape') cancels++ })
    document.body.appendChild(input)
    input.focus()
    dialog.alert({ title: 'A', message: 'B' })
    await settle()
    const key = (type) => document.activeElement.dispatchEvent(
      new KeyboardEvent(type, { key: 'Escape', bubbles: true }))
    key('keydown')
    await settle()
    key('keyup')
    await settle()
    expect(cancels).toBe(0)
    expect(document.activeElement).toBe(input)
  })

  it('keyup 을 못 받고 창이 초점을 잃어도 닫으면 바로 돌아간다', async () => {
    opener.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }))
    window.dispatchEvent(new Event('blur'))
    dialog.alert({ title: 'A', message: 'B' })
    await settle()
    button('확인').click()
    await settle()
    expect(document.activeElement).toBe(opener)
  })

  it.each([
    ['창이 초점을 잃으면', () => window.dispatchEvent(new Event('blur'))],
    ['새 키가 눌리면', (el) => el.dispatchEvent(new KeyboardEvent('keydown', { key: 'a', bubbles: true }))],
  ])('닫은 뒤 keyup 을 못 받고 %s 나중의 Enter 가 초점을 옮기지 않는다', async (_, lose) => {
    const input = document.createElement('input')
    document.body.appendChild(input)
    dialog.alert({ title: 'A', message: 'B' })
    await settle()
    button('확인').dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }))
    button('확인').click()
    await settle()
    lose(input)
    input.focus()
    input.dispatchEvent(new KeyboardEvent('keyup', { key: 'Enter', bubbles: true }))
    await settle()
    expect(document.activeElement).toBe(input)
  })

  it('Enter 로 닫으면 키를 뗄 때까지 입력칸에 초점을 돌리지 않는다', async () => {
    const input = document.createElement('input')
    let saves = 0
    input.addEventListener('keyup', e => { if (e.key === 'Enter') saves++ })
    document.body.appendChild(input)
    input.focus()
    dialog.alert({ title: 'A', message: 'B' })
    await settle()
    const key = (type) => document.activeElement.dispatchEvent(
      new KeyboardEvent(type, { key: 'Enter', bubbles: true }))
    // 브라우저의 순서: 단추 위 keydown 이 click 을 내고, 화면이 바뀐 뒤 keyup 이 온다
    key('keydown')
    button('확인').click()
    await settle()
    key('keyup')
    expect(saves, '닫는 Enter 가 입력칸의 저장을 다시 불렀다').toBe(0)
    await settle()
    expect(document.activeElement).toBe(input)
  })

  it('열리면 data-autofocus 로 초점이 간다', async () => {
    const w = mount({
      render: () => withDirectives(
        h('div', [h('button', '앞'), h('input', { 'data-autofocus': '' })]), [[vModalFocus]]),
    }, { attachTo: document.body })
    expect(document.activeElement).toBe(w.find('input').element)
    w.unmount()
  })

  it('Tab 은 모달 안에서 돈다', async () => {
    dialog.confirm({ title: 'A', message: 'B' })
    await settle()
    button('확인').focus()
    await tab()
    expect(document.activeElement, '마지막에서 처음으로 돌지 않는다').toBe(button('취소'))
    await tab(true)
    expect(document.activeElement, '처음에서 마지막으로 돌지 않는다').toBe(button('확인'))
    opener.focus()
    await tab()
    expect(document.activeElement, '밖에 있던 초점이 들어오지 않는다').toBe(button('취소'))
  })

  it('danger 2단계로 넘어가면 초점은 취소에 있다', async () => {
    dialog.confirm({ title: 'A', message: 'B', level: 'danger', finalConfirmText: '마감 확정' })
    await settle()
    button('확인').focus()
    button('확인').click()
    await settle()
    expect(button('마감 확정'), '2단계로 넘어가지 않았다').toBeTruthy()
    expect(document.activeElement).toBe(button('취소'))
  })
})

describe('파일 가져오기', () => {
  it('파일 입력이 display:none 으로 빠지지 않는다', async () => {
    setActivePinia(createPinia())
    const w = mount(ClassesTab, { attachTo: document.body })
    await settle()
    const input = w.find('input[type="file"]')
    expect(input.exists()).toBe(true)
    // jsdom 은 CSS 를 적용하지 않으므로 클래스·인라인 값을 본다
    expect(input.classes()).not.toContain('hidden')
    expect(input.element.style.display).not.toBe('none')
    w.unmount()
  })
})
