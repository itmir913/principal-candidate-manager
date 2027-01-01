// @vitest-environment jsdom
/**
 * 개요의 "첫 번째 라운드 시작 전" 체크리스트는 라운드가 하나도 없을 때만 나온다.
 * 마감만 남은 상태는 `round` 가 null 이라, 그것만 보면 다시 나온다.
 */
import { describe, it, expect, vi, beforeEach } from 'vitest'
import { mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { settle } from './settle.js'
import OverviewTab from '../src/components/admin/OverviewTab.vue'

let totalRounds = 0

vi.mock('axios', () => ({
  default: {
    get: vi.fn(async (url) => {
      if (url === '/api/overview') {
        return { data: {
          version: '0', server_addr: 'x', round: null, classes: [], graduated: null,
          universities: [],
          all_time: { total_rounds: totalRounds, total_applicants: 0, confirmed: 0, abandoned: 0 },
        } }
      }
      if (url.includes('students')) return { data: { rows: [], total: 0 } }
      return { data: [] }
    }),
    interceptors: { request: { use: vi.fn() }, response: { use: vi.fn() } },
  },
}))

async function render() {
  const w = mount(OverviewTab)
  await settle()
  return w
}

describe('개요 준비 체크리스트', () => {
  beforeEach(() => setActivePinia(createPinia()))

  it('라운드가 없으면 나온다', async () => {
    totalRounds = 0
    expect((await render()).text()).toContain('첫 번째 라운드 시작 전 준비 체크리스트')
  })

  it('라운드가 하나라도 있으면 나오지 않는다', async () => {
    totalRounds = 1
    const text = (await render()).text()
    expect(text, '개요 본문이 그려지지 않았다').toContain('전체 누적 통계')
    expect(text).not.toContain('첫 번째 라운드 시작 전 준비 체크리스트')
  })
})
