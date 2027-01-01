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
