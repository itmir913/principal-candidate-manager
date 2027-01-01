// @vitest-environment jsdom
/**
 * 관리자 [라운드] — "라운드 목록" 접기.
 * 판별력의 소재: 제목 버튼을 눌러 aria-expanded·목록·[+ 라운드 열기] 의 표시 상태를 본다.
 * 레이아웃 폭은 jsdom 이 계산하지 않으므로 보지 않는다.
 */
import { describe, it, expect, vi, beforeEach } from 'vitest'
import { settle } from './settle.js'
import { mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'

vi.mock('axios', () => {
  const ok = (data) => Promise.resolve({ data, headers: {} })
  const get = (url = '') => /\/api\/rounds$/.test(String(url))
    ? ok([{ id: 1, status: 'CLOSED', opened_at: '2026-03-02T00:00:00Z', closed_at: '2026-03-10T00:00:00Z',
            finalized_at: null, needs_recalc: false }])
    : ok([])
  const axios = {
    get, post: () => ok({}), put: () => ok({}), patch: () => ok({}), delete: () => ok({}),
    interceptors: { request: { use: () => {} }, response: { use: () => {} } },
  }
  return { default: axios, ...axios }
})

describe('라운드 목록 접기', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    localStorage.clear()
  })

  it('접으면 목록과 라운드 열기가 숨고, 다시 누르면 돌아온다', async () => {
    const RoundsTab = (await import('../src/components/admin/RoundsTab.vue')).default
    const wrapper = mount(RoundsTab, {
      attachTo: document.body,
      global: { stubs: { RouterLink: true, RouterView: true } },
    })
    await settle()

    const toggle = wrapper.findAll('button').find((b) => b.text() === '라운드 목록')
    const open = wrapper.findAll('button').find((b) => b.text() === '+ 라운드 열기')
    const card = () => wrapper.findAll('.cursor-pointer').find((d) => d.text().includes('1차 라운드'))
    expect(toggle.attributes('aria-expanded')).toBe('true')
    expect(card().isVisible()).toBe(true)
    expect(open.classes()).not.toContain('invisible')

    await toggle.trigger('click')
    expect(toggle.attributes('aria-expanded')).toBe('false')
    expect(card().isVisible()).toBe(false)
    expect(open.classes()).toContain('invisible')

    await toggle.trigger('click')
    expect(card().isVisible()).toBe(true)
    expect(open.classes()).not.toContain('invisible')
    wrapper.unmount()
  })

  it('접은 채여도 목록 조회 실패가 보인다', async () => {
    const axios = (await import('axios')).default
    const get = axios.get
    axios.get = (url) => /\/api\/rounds$/.test(String(url))
      ? Promise.reject(Object.assign(new Error('x'), { response: { status: 500, data: '목록실패', headers: {} } }))
      : get(url)
    const RoundsTab = (await import('../src/components/admin/RoundsTab.vue')).default
    const wrapper = mount(RoundsTab, {
      attachTo: document.body,
      global: { stubs: { RouterLink: true, RouterView: true } },
    })
    await settle()
    await wrapper.findAll('button').find((b) => b.text() === '라운드 목록').trigger('click')
    const error = wrapper.findAll('div').filter((d) => d.text().startsWith('라운드 목록을 불러오지 못했습니다')).at(-1)
    expect(error.isVisible()).toBe(true)
    axios.get = get
    wrapper.unmount()
  })
})
