import glob,re,pathlib
S=pathlib.Path('/private/tmp/claude-501/s/415579888317/scratchpad')
css=''.join(pathlib.Path(f).read_text() for f in sorted(glob.glob('dist/assets/*.css')) if 'manual' not in f)
css=re.sub(r'url\((["\']?)(\./|/assets/)',r'url(\1../dist/assets/',css)
glass='''
:root[data-glass]{
  --color-canvas:transparent;
  --color-surface:rgb(255 255 255/.48);
  --color-surface-sunken:rgb(255 255 255/.3);
  --color-surface-muted:rgb(255 255 255/.36);
  --color-surface-subtle:rgb(255 255 255/.34);
  --color-brand-soft:rgb(238 242 255/.6);
  --color-line:rgb(71 85 105/.28);
  --color-line-soft:rgb(71 85 105/.18);
  --color-line-strong:rgb(71 85 105/.42);
  --color-line-warm:rgb(71 85 105/.24);
  --shadow-panel:0 0 0 1px rgb(100 116 139/.38),inset 0 1px 0 1px rgb(255 255 255/.95),0 12px 30px -12px oklch(.45 .14 275/.45);
  --shadow-panel-flat:var(--shadow-panel);
  --shadow-raised:0 0 0 1px rgb(100 116 139/.38),inset 0 1px 0 1px rgb(255 255 255/.95),0 24px 56px -20px oklch(.45 .14 275/.55);
  --shadow-popover:0 0 0 1px rgb(100 116 139/.4),0 18px 44px -12px rgb(15 23 42/.35);
}
:root[data-glass] body{min-height:100vh;background:
  radial-gradient(60rem 42rem at 0% 0%,oklch(.84 .12 280),transparent 70%),
  radial-gradient(52rem 42rem at 100% 8%,oklch(.87 .1 220),transparent 70%),
  radial-gradient(62rem 52rem at 58% 100%,oklch(.87 .1 325),transparent 70%),#eef0fa;
  background-attachment:fixed}
/* 붙는 것·뜨는 것·입력칸은 비치지 않는다 */
:root[data-glass] :is(.fixed,.sticky,thead,input,select,textarea){--color-surface:#fff;--color-surface-sunken:#f1f5f9;--color-brand-soft:#f1ebfe}
:root[data-glass] .fixed.inset-0{backdrop-filter:blur(6px)}
:root[data-glass] .h-screen>aside{--color-surface:#e8ebf5;--color-surface-warm:#dde2f0;box-shadow:1px 0 0 rgb(71 85 105/.2),4px 0 16px -8px oklch(.45 .12 275/.35)}
/* 강조색은 단추와 같은 보라 계열. 선택 배경은 흰색이 아니라 보라를 옅게 얹는다 */
:root[data-glass],:root[data-glass] .h-screen>aside{--color-brand:#6d28d9;--color-brand-strong:#5b21b6;--color-brand-soft:rgb(139 92 246/.17);--color-brand-tint:rgb(139 92 246/.2);--color-brand-line:rgb(124 58 237/.4)}
/* 호버: 흰색으로 덮지 않고 보라를 옅게 얹는다 */
:root[data-glass] nav button{transition:background-color .12s,box-shadow .12s}
:root[data-glass] nav button[style*="font-weight: 600"]{box-shadow:inset 0 0 0 1px rgb(124 58 237/.35)}
:root[data-glass] nav button:not([style*="font-weight: 600"]):hover{background:rgb(139 92 246/.09)!important}
:root[data-glass] nav button[style*="font-weight: 600"]:hover{background:rgb(139 92 246/.24)!important}
:root[data-glass] .hover\\:bg-slate-50:hover{background-color:transparent!important}
:root[data-glass] tbody tr:hover td{box-shadow:inset 0 0 0 999px rgb(15 23 42/.06)}
:root[data-glass] [style*="var(--color-surface-subtle)"]:hover{background:var(--color-brand-soft)!important;cursor:pointer}
:root[data-glass] [data-role]{transition:filter .12s}
:root[data-glass] [data-role]:not(:disabled):hover{filter:brightness(1.12) saturate(1.1)}
:root[data-glass] [data-role=secondary]:not(:disabled):hover{filter:brightness(.95)}
:root[data-glass] [data-role]:not(:disabled):active{filter:brightness(.9)}
:root[data-glass] #app :is(.cursor-pointer,[style*="cursor: pointer"]):not(button,tr,input,select):hover{filter:brightness(.97)}
/* 사이드바 아래 상태·계정: 카드를 없애고 사이드바 면에 그대로 둔다(위 구분선만 남는다) */
:root[data-glass] .h-screen>aside [style*="var(--color-surface-warm)"]{background:transparent!important;border-radius:0!important;padding:6px 8px!important}
/* 단추: 역할이 같으면 색이 같다 */
:root[data-glass] [data-role]{border:1px solid rgb(255 255 255/.4)!important;color:#fff!important;box-shadow:inset 0 1px 0 rgb(255 255 255/.45),0 0 0 1px var(--ring),0 6px 16px -8px var(--ring)!important}
:root[data-glass] [data-role=primary]{--ring:rgb(91 33 182/.65);background:linear-gradient(135deg,rgb(79 70 229/.94),rgb(124 58 237/.9))!important}
:root[data-glass] [data-role=confirm]{--ring:rgb(21 101 52/.65);background:linear-gradient(135deg,rgb(21 128 61/.95),rgb(4 120 87/.9))!important}
:root[data-glass] [data-role=danger]{--ring:rgb(159 18 57/.65);background:linear-gradient(135deg,rgb(220 38 38/.93),rgb(190 18 60/.9))!important}
:root[data-glass] [data-role=caution]{--ring:rgb(146 64 14/.65);background:linear-gradient(135deg,rgb(180 83 9/.95),rgb(146 64 14/.92))!important}
:root[data-glass] [data-role=secondary]{--ring:rgb(100 116 139/.45);background:linear-gradient(180deg,rgb(255 255 255/.85),rgb(255 255 255/.5))!important;color:var(--color-ink-soft)!important}
:root[data-glass] [data-role]:disabled{opacity:.45}
:root[data-glass] .pick{box-shadow:var(--shadow-panel)}
/* 선택지: 흐린 글씨 진하게 */
:root[data-ink]{--color-ink-muted:#556275;--color-ink-faint:#3f4b5e;--color-success:#15803d;--color-danger:#dc2626}
/* ── 감사 반영 ── */
/* H1 종료=파랑(되돌릴 수 있음), 마감=진한 채움(최종) */
:root[data-glass] [data-status=closed]{background:#dbeafe!important;color:#1e40af!important;border-color:#93c5fd!important}
:root[data-glass] [data-status=final]{background:#3b0764!important;color:#fff!important;border-color:#3b0764!important}
/* H3·L1 상태 글자와 회색 위계 */
:root[data-ink]{--color-ink-soft:#2f3a4d;--color-ink-faint:#44506a;--color-ink-muted:#4d586c;--color-success:#166534;--color-success-strong:#14532d;--color-danger:#b91c1c;--color-danger-strong:#991b1b;--color-caution:#92400e;--color-caution-strong:#78350f}
/* H2·M2 옅은 단추 */
:root[data-glass] [data-role][data-weak]{color:var(--fg)!important;background:var(--tint)!important;border-color:var(--edge)!important;box-shadow:none!important}
:root[data-glass] [data-role=primary]{--fg:#4c1d95;--tint:rgb(139 92 246/.16);--edge:rgb(109 40 217/.6)}
:root[data-glass] [data-role=confirm]{--fg:#14532d;--tint:rgb(34 197 94/.16);--edge:rgb(21 128 61/.65)}
:root[data-glass] [data-role=danger]{--fg:#991b1b;--tint:rgb(239 68 68/.12);--edge:rgb(185 28 28/.6)}
:root[data-glass] [data-role=caution]{--fg:#78350f;--tint:rgb(245 158 11/.18);--edge:rgb(146 64 14/.6)}
/* M1 붙는 제목 줄은 비치지 않는다 */
:root[data-glass] :is(.round-card-head,.round-card-th){--color-surface:#fff;--color-surface-strong:#e2e8f0}
/* 결과 표 위에 붙는 단추 줄: 지금 앱은 배경이 없어 스크롤한 내용과 겹친다. 불투명 바탕을 준다 */
:root[data-glass] #app .sticky.top-0.z-10:not(thead):not(tr){background:#eef0f7;border-bottom:1px solid #c5cbdb;padding-inline:10px!important;margin-inline:-10px!important}
:root[data-ink]{--color-danger-light:#b91c1c;--color-success-light:#166534}
/* 한글은 어절 단위로 줄바꿈. 끊을 곳 없는 긴 문자열(주소 등)은 넘치지 않게 끊는다 */
:root body{word-break:keep-all;overflow-wrap:break-word}
:root #app :is(h1,h2,h3){text-wrap:balance}
/* 카드 안의 작은 카드(옅은 바탕 + 둥근 모서리)도 경계가 보여야 한다. 사이드바는 제외 */
:root[data-glass] #app main :is(.rounded,.rounded-lg,.rounded-xl,.rounded-2xl,[style*="border-radius"]):is([style*="background: var(--color-surface-sunken)"],[style*="background: var(--color-surface-subtle)"],[style*="background: var(--color-surface-muted)"],[style*="background: var(--color-surface-warm)"],.bg-slate-50,.bg-slate-100):not(button,input,select,textarea){background:rgb(255 255 255/.72)!important;box-shadow:0 0 0 1px rgb(100 116 139/.38),0 2px 6px -2px rgb(51 65 85/.18)!important}
/* M3 남은 파랑 */
:root[data-glass],:root[data-glass] .h-screen>aside{--color-brand-deep:#4c1d95;--color-brand-light:#7c3aed;--color-brand-line-strong:#a78bfa;--color-blue-400:#a78bfa;--color-blue-600:#6d28d9;--color-blue-700:#5b21b6}
/* M4 호버는 어둡게(흰 글자 대비 유지) */
:root[data-glass] [data-role]:not(:disabled):hover{filter:none!important}
:root[data-glass] [data-role=primary]:not([data-weak],:disabled):hover{background:linear-gradient(135deg,#4338ca,#6d28d9)!important}
:root[data-glass] [data-role=confirm]:not([data-weak],:disabled):hover{background:linear-gradient(135deg,#166534,#065f46)!important}
:root[data-glass] [data-role=danger]:not([data-weak],:disabled):hover{background:linear-gradient(135deg,#b91c1c,#9f1239)!important}
:root[data-glass] [data-role=caution]:not([data-weak],:disabled):hover{background:linear-gradient(135deg,#92400e,#78350f)!important}
:root[data-glass] [data-role][data-weak]:not(:disabled):hover,:root[data-glass] [data-role=secondary]:not(:disabled):hover{box-shadow:inset 0 0 0 999px rgb(15 23 42/.07)!important}
/* M5 입력칸 테두리 */
:root[data-glass] #app :is(input:not([type=checkbox],[type=radio],[type=file]),select,textarea){border-color:#6b7588!important}
/* L3 잠긴 단추: 흐리게 하지 않고 역할 색의 옅은 면 + 점선 */
:root[data-glass] [data-role]:disabled{opacity:1!important;color:#475569!important;background:rgb(100 116 139/.14)!important;border:1px dashed #64748b!important;box-shadow:none!important;cursor:not-allowed!important}
/* L2 바탕을 조용하게(끄면 이전의 진한 바탕) */
:root[data-glass][data-calm] body{background:
  radial-gradient(60rem 42rem at 0% 0%,oklch(.89 .065 285),transparent 70%),
  radial-gradient(52rem 42rem at 100% 8%,oklch(.92 .045 250),transparent 70%),
  radial-gradient(62rem 52rem at 58% 100%,oklch(.92 .04 310),transparent 70%),#eef0f7;background-attachment:fixed}
:root[data-glass][data-fine]{
  --color-surface:rgb(255 255 255/.4);
  --color-surface-subtle:rgb(255 255 255/.28);
  --color-surface-sunken:rgb(255 255 255/.28);
  --color-line:rgb(71 85 105/.2);
  --color-line-soft:rgb(71 85 105/.13);
  --shadow-panel:0 0 0 1px rgb(71 85 105/.26),inset 0 1px 0 rgb(255 255 255/.9),0 1px 2px rgb(30 27 75/.05),0 12px 28px -16px rgb(49 46 129/.28);
  --shadow-raised:0 0 0 1px rgb(71 85 105/.26),inset 0 1px 0 rgb(255 255 255/.9),0 2px 4px rgb(30 27 75/.05),0 28px 56px -28px rgb(49 46 129/.36);
}
:root[data-glass][data-fine] #app :is([style*="--shadow-panel"],[style*="--shadow-raised"],.shadow-panel):not(button,.round-card-head){background-image:linear-gradient(135deg,rgb(255 255 255/.5),rgb(255 255 255/.1) 45%,rgb(255 255 255/.28))!important}
:root[data-glass][data-fine][data-calm] body{background:
  radial-gradient(50rem 38rem at 20% 0%,oklch(.87 .07 290),transparent 70%),
  radial-gradient(44rem 38rem at 100% 16%,oklch(.9 .05 255),transparent 70%),
  radial-gradient(46rem 34rem at 80% 80%,oklch(.89 .06 297),transparent 70%),
  radial-gradient(44rem 34rem at 22% 100%,oklch(.91 .045 265),transparent 70%),#eef0f8;background-attachment:fixed}
:root[data-glass][data-fine] #app main :is(.rounded,.rounded-lg,.rounded-xl,.rounded-2xl,[style*="border-radius"]):is([style*="background: var(--color-surface-sunken)"],[style*="background: var(--color-surface-subtle)"],[style*="background: var(--color-surface-muted)"],[style*="background: var(--color-surface-warm)"],.bg-slate-50,.bg-slate-100):not(button,input,select,textarea){background:rgb(255 255 255/.42)!important;box-shadow:0 0 0 1px rgb(71 85 105/.22)!important}
:root[data-glass][data-fine] [data-role=primary]{--rim:#5b21b6;--fill:linear-gradient(180deg,#7446e8,#6430d8)}
:root[data-glass][data-fine] [data-role=confirm]{--rim:#14532d;--fill:linear-gradient(180deg,#1b8044,#166b3a)}
:root[data-glass][data-fine] [data-role=danger]{--rim:#9f1239;--fill:linear-gradient(180deg,#d42a3c,#bb1a3c)}
:root[data-glass][data-fine] [data-role=caution]{--rim:#78350f;--fill:linear-gradient(180deg,#b3570f,#984510)}
:root[data-glass][data-fine] [data-role]:not([data-weak],[data-role=secondary],:disabled){border:1px solid var(--rim)!important;box-shadow:inset 0 1px 0 rgb(255 255 255/.28),0 1px 2px rgb(30 27 75/.12),0 6px 14px -8px var(--rim)!important}
:root[data-glass][data-fine] [data-role]:not([data-weak],[data-role=secondary],:disabled,:hover){background:var(--fill)!important}
:root[data-glass][data-fine] [data-role=secondary]:not(:disabled){border:1px solid rgb(71 85 105/.34)!important;background:linear-gradient(180deg,rgb(255 255 255/.82),rgb(255 255 255/.56))!important}
:root[data-glass][data-fine] [data-role=secondary]:not(:disabled,:hover){box-shadow:inset 0 1px 0 #fff,0 1px 2px rgb(30 27 75/.06)!important}
:root[data-glass][data-fine] #app .sticky.top-0.z-10:not(thead):not(tr){background:#f3f3fb!important;border:1px solid rgb(71 85 105/.24)!important;border-radius:12px}
:root[data-glass][data-fine] [data-role]:disabled{color:#3f4b5e!important}

/* 작은 카드: 자기 테두리가 있는 것은 링을 겹치지 않고, 개요의 주황·빨강 카드에도 같은 링 */
:root[data-glass] #app main [style*="border: 1px"]:not(button,input,select,textarea):is([style*="surface-sunken"],[style*="surface-subtle"]){box-shadow:none!important}
:root[data-glass] #app main .rounded-xl.text-center:is([style*="-soft)"],[style*="-tint)"]){box-shadow:0 0 0 1px rgb(71 85 105/.3)!important}
'''
names=[('buttons','단추 견본'),('login','로그인'),('overview','관리자 · 개요'),('rounds','관리자 · 라운드'),('results_closed','결과 · 종료'),('results_final','결과 · 마감'),('confirm','확인창'),('teacher','담임 · 지원자 등록'),('teacher_results','담임 · 라운드 결과')]
row=lambda role,title,use,labels: f'<div class="rounded-xl bg-surface" style="box-shadow:var(--shadow-panel);padding:18px 22px;margin-bottom:16px"><p class="text-lg font-bold" style="color:var(--color-ink)">{title}</p><p class="text-base" style="color:var(--color-ink-faint);margin:2px 0 12px">{use}</p><div style="display:flex;gap:10px;flex-wrap:wrap">'+''.join(f'<button data-role="{role}" class="text-base font-semibold" style="padding:8px 16px;border-radius:8px;border:1px solid var(--color-line);background:var(--color-surface);cursor:pointer">{x}</button>' for x in labels)+'</div></div>'
(S/'snap'/'buttons.html').write_text('<div style="max-width:760px;margin:0 auto;padding:32px">'
 +row('primary','주 작업 · 보라','저장, 추가, 조회, 계산처럼 화면의 기본 행동',['저장','+ 추가','조회','점수 전체 재계산','로그인'])
 +row('confirm','확정 · 초록','선발이나 입력을 확정하는 행동',['추천 확정','입력 완료 확정'])
 +row('caution','주의 · 주황','여러 건을 한 번에 바꾸거나 판정을 바꾸는 행동',['자동 추천 확정','미선발 처리','미선발 해제'])
 +row('danger','위험 · 빨강','지우거나, 되돌리기 어렵거나, 남의 입력을 막는 행동',['삭제','포기하기','추천 취소','종료하기','마감하기'])
 +'<div class="rounded-xl bg-surface" style="box-shadow:var(--shadow-panel);padding:18px 22px;margin-bottom:16px"><p class="text-lg font-bold" style="color:var(--color-ink)">옅은 단추</p><p class="text-base" style="color:var(--color-ink-faint);margin:2px 0 12px">표 안에서 행마다 반복되는 단추, 위험 확인의 1단계</p><div style="display:flex;gap:10px;flex-wrap:wrap">'+''.join(f'<button data-role="{r}" data-weak class="text-base font-semibold" style="padding:8px 16px;border-radius:8px;border:1px solid;cursor:pointer">{x}</button>' for r,x in [('primary','수정'),('confirm','추천 확정'),('caution','미선발 처리'),('danger','추천 취소')])+'</div></div>'
 +row('secondary','보조 · 흰 유리','취소, 이동, 내려받기',['취소','다시 열기','양식 다운로드','내보내기','< 이전','다음 >'])
 +'</div>')
names_role='''
function roles(root){
 for(const e of root.querySelectorAll('span,div')){if(e.childElementCount)continue;const t=e.textContent.trim()
  if(t==='종료'&&/brand-tint/.test(e.getAttribute('style')||''))e.dataset.status='closed'
  if(t==='마감'&&/violet-tint/.test(e.getAttribute('style')||''))e.dataset.status='final'}
 for(const b of root.querySelectorAll('button:not([data-role]),label[style*="background"]')){
  if(b.closest('nav,aside,#bar'))continue
  const s=b.getAttribute('style')||'',c=b.className||'',t=b.textContent.trim()
  const bg=(s.match(/background(?:-color)?:\\s*var\\(--color-([\\w-]+)\\)/)||[])[1]||''
  const ink=(s.match(/(?:^|;)\\s*color:\\s*var\\(--color-([\\w-]+)\\)/)||[])[1]||''
  const boxed=/rounded/.test(c)||/border-radius/.test(s)
  if(!boxed||/도움말|순위$/.test(t))continue
  let r
  if(/^확정 취소$/.test(t))r='secondary'
  else if(/다운로드|내보내기|CSV|명단|정원 현황|선발 현황|다시 열기|새로고침|되돌리기|^보기$|이전|다음/.test(t))r='secondary'
  else if(/^(danger)/.test(bg)||/^danger/.test(ink)||/마감하기|추천 취소|추천 포기/.test(t))r='danger'
  else if(/^caution/.test(bg)||/^caution/.test(ink))r='caution'
  else if(/^취소$|닫기/.test(t))r='secondary'
  else if(/추천 확정$|입력 완료 확정/.test(t))r='confirm'
  else if(/^(brand|indigo|success|emerald)$/.test(bg)||/bg-brand/.test(c))r='primary'
  else if(bg.startsWith('surface'))r='secondary'
  if(!r)continue
  b.dataset.role=r
  /* 표 안에서 행마다 반복되는 단추, 확인창 1단계의 위험 단추는 같은 색의 옅은 유리 */
  if(r!=='secondary'&&(b.closest('tbody')||(r==='danger'&&b.closest('.fixed')&&bg.startsWith('surface'))))b.dataset.weak=''
 }}
function layout(k,root){
 if(!['rounds','results_closed','results_final'].includes(k))return
 const row=[...root.querySelectorAll('main div')].find(e=>/lg:flex-row/.test(e.className)); if(!row)return
 const [side,body]=row.children, [head,list]=side.children, label=head.firstElementChild, open=head.querySelector('button')
 const t=document.createElement('button'); t.type='button'; t.className=label.className; t.style.cssText=(label.getAttribute('style')||'')+';display:flex;align-items:center;gap:6px;cursor:pointer;background:none;border:0;padding:0'
 const name=label.textContent.trim(); label.replaceWith(t)
 const set=c=>{t.setAttribute('aria-expanded',String(!c))
  t.innerHTML='<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="'+(c?'m9 6 6 6-6 6':'m6 9 6 6 6-6')+'"/></svg>'
  t.append(name)
  list.style.display=c?'none':''; if(open)open.style.visibility=c?'hidden':''
  row.style.flexDirection=c?'column':''; row.style.alignItems=c?'stretch':''; row.style.gap=c?'12px':''
  side.style.width=c?'auto':''; head.style.marginBottom=c?'0':''}
 t.onclick=()=>set(t.getAttribute('aria-expanded')==='true'); set(false)
}
'''
tpl=''.join(f'<template id="t-{k}">{(S/"snap"/(k+".html")).read_text()}</template>' for k,_ in names)
btns=''.join(f'<button data-s="{k}">{v}</button>' for k,v in names)
html=f'''<!doctype html><html lang="ko" data-glass data-ink data-calm data-fine><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>유리 질감 목업 (현재 화면 기반)</title><style>{css}</style><style>{glass}
#bar{{position:fixed;right:16px;bottom:16px;z-index:1000;display:flex;gap:6px;padding:8px;border-radius:12px;background:#0f172a;color:#fff;font:16px sans-serif}}
#bar button{{color:#fff;padding:4px 10px;border-radius:8px;border:1px solid #475569;cursor:pointer}}#bar button[aria-pressed=true]{{background:#7c3aed;border-color:#a78bfa;color:#fff}}#bar button:hover{{filter:brightness(1.25)}}</style></head>
<body><div id="app"></div>{tpl}<div id="bar">{btns}<span>|</span><button id="g">유리</button><button id="c">바탕 은은하게</button><button id="f">세련된 유리</button><button id="i">글씨 진하게</button></div>
<script>
const R=document.documentElement,A=document.getElementById('app')
{names_role}
function show(k){{A.replaceChildren(document.getElementById('t-'+k).content.cloneNode(true));layout(k,A);roles(A);location.hash=k;for(const b of document.querySelectorAll('[data-s]'))b.setAttribute('aria-pressed',b.dataset.s===k)}}
const SCREEN={{'라운드 결과':'teacher_results','개요':'overview','라운드 관리':'rounds','지원자 등록':'teacher'}}
A.addEventListener('click',e=>{{const b=e.target.closest('nav button');if(!b)return;const name=b.textContent.trim();if(SCREEN[name]){{show(SCREEN[name]);return}}
 const on=A.querySelector('nav button[style*="font-weight: 600"]');if(on&&on!==b){{const x=on.getAttribute('style');on.setAttribute('style',b.getAttribute('style'));b.setAttribute('style',x)}}}})
for(const b of document.querySelectorAll('[data-s]'))b.onclick=()=>show(b.dataset.s)
for(const [id,attr] of [['g','data-glass'],['i','data-ink'],['c','data-calm'],['f','data-fine']]){{const b=document.getElementById(id),s=()=>b.setAttribute('aria-pressed',R.hasAttribute(attr));b.onclick=()=>{{R.toggleAttribute(attr);s()}};s()}}
show(location.hash.slice(1)||'rounds')
</script></body></html>'''
pathlib.Path('redesign-candidates/glass.html').write_text(html)
