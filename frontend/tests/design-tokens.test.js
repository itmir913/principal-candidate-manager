// .vue 의 색 리터럴(hex·rgb·hsl·oklch·white)을 막고, var(--color-*·--shadow-*) 이름이 정의돼 있는지 본다.
// 판별력: 화면에 hex 하나를 되살리거나 var() 안의 토큰 이름에 오타를 내면 해당 테스트가 실패한다.
// 못 보는 것:
// - 클래스로 쓴 토큰의 오타(bg-surfce 같은 것)
// - Tailwind 팔레트 클래스(bg-slate-50 등)와 white 밖의 색 이름. 팔레트 클래스는 아직 화면에 남아 있다
// - 토큰을 다른 정의된 토큰이나 다른 쓰임새(면 자리에 선)로 잘못 쓴 것
import { describe, it, expect } from 'vitest'
import { readFileSync, readdirSync } from 'node:fs'
import { join } from 'node:path'

const SRC = join(__dirname, '..', 'src')
const files = readdirSync(SRC, { recursive: true }).filter((f) => f.endsWith('.vue'))
const read = (f) => readFileSync(join(SRC, f), 'utf8')
const stripComments = (s) =>
  s.replace(/<!--[\s\S]*?-->/g, '').replace(/\/\*[\s\S]*?\*\//g, '').replace(/^\s*\/\/.*$/gm, '')
const LITERAL = /#[0-9a-fA-F]{3,8}\b|rgba?\(|hsla?\(|oklch\(|\bwhite\b(?![-\w])|\bbg-white\b|\btext-white\b/g
const defined = new Set(
  [...read('style.css').matchAll(/^\s+(--(?:color|shadow)-[\w-]+):/gm)].map((m) => m[1]),
)

describe('디자인 토큰', () => {
  it('화면 파일을 실제로 읽었다', () => {
    expect(files).toContain(join('views', 'AdminView.vue'))
    expect(defined.size).toBeGreaterThan(0)
  })
  it('화면 파일에 색 값을 직접 쓰지 않는다', () => {
    const found = files.flatMap((f) => (stripComments(read(f)).match(LITERAL) ?? []).map((m) => `${f}: ${m}`))
    expect(found).toEqual([])
  })
  it('쓰는 토큰은 모두 정의돼 있다', () => {
    const missing = files.flatMap((f) =>
      [...read(f).matchAll(/var\((--(?:color|shadow)-[\w-]*)/g)]
        .filter((m) => !defined.has(m[1]))
        .map((m) => `${f}: ${m[1]}`),
    )
    expect(missing).toEqual([])
  })
})
