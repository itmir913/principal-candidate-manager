// @vitest-environment jsdom
/**
 * 관리자 [전형요소] — "전형요소 목록" 접기.
 * 판별력의 소재: 제목 버튼을 눌러 aria-expanded·목록·[+ 전형요소 추가] 의 표시 상태를 본다.
 * 레이아웃 폭은 jsdom 이 계산하지 않으므로 보지 않는다.
 */
import { describe, it, expect, vi, beforeEach } from 'vitest'
import { settle } from './settle.js'
import { mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'

vi.mock('axios', () => {
  const ok = (data) => Promise.resolve({ data, headers: {} })
  const get = (url = '') => /\/areas$/.test(String(url))
    ? ok([{ id: 1, name: '교과 성적', max_score: 80, calc_type: 'NUMERIC', teacher_editable: false,
            lookup_scope: 'SIMPLE', match_mode: 'UPPER', unit: '등급' }])
    : ok([])
  const axios = {
    get, post: () => ok({}), put: () => ok({}), patch: () => ok({}), delete: () => ok({}),
    interceptors: { request: { use: () => {} }, response: { use: () => {} } },
  }
  return { default: axios, ...axios }
})

describe('전형요소 목록 접기', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    localStorage.clear()
  })

  it('접으면 목록과 전형요소 추가가 숨고, 다시 누르면 돌아온다', async () => {
    const AreasTab = (await import('../src/components/admin/AreasTab.vue')).default
    const wrapper = mount(AreasTab, {
      attachTo: document.body,
      global: { stubs: { RouterLink: true, RouterView: true } },
    })
    await settle()

    const toggle = wrapper.findAll('button').find((b) => b.text() === '전형요소 목록')
    const open = wrapper.findAll('button').find((b) => b.text() === '+ 전형요소 추가')
    const card = () => wrapper.findAll('.cursor-pointer').find((d) => d.text().includes('교과 성적'))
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
})
