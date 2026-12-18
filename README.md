# 가운데땅 전투 (Battle for Middle-earth)

톨킨의 『호빗』과 『반지의 제왕』에 바치는 **비상업 팬 프로젝트**로, 웹과 iOS·안드로이드 앱으로 즐기는 수집형 카드 배틀 게임입니다.

## 저장소 구조 (npm workspaces 모노레포)

```
apps/
  web/       @meb/web     웹 (Vite + React, GSAP, WebAudio) → Vercel
  mobile/    @meb/mobile  앱 (Expo + React Native + Skia) → APK · IPA
packages/
  core/      @meb/core    공통 게임 규칙: 엔진, AI, 스토리, 덱 규칙 + 규칙 명세 테스트
tools/                    웹의 그래픽·소리를 앱용 파일로 뽑는 도구, 웹·앱 아이콘 생성
```

웹과 앱은 공통 규칙을 `@meb/core/engine/...`, `@meb/core/ai/...`, `@meb/core/story/...`처럼 **패키지 이름으로** 불러옵니다.
`@meb/core`는 빌드 없이 TypeScript 원본을 그대로 내보내고, Vite와 Metro가 각각 직접 컴파일합니다.

## 실행

```bash
npm install          # 저장소 루트에서 한 번 (모든 워크스페이스 설치)
npm run dev          # 웹 개발 서버 (apps/web)
npm run build        # 웹 빌드 → apps/web/dist
npm test             # 공통 규칙 테스트 + 웹 그림 파일 확인
npm run typecheck    # core · web · mobile 타입 검사
npm run mobile       # 앱 개발 서버 (Expo Go로 접속)
npm run icons        # 웹 파비콘과 앱 아이콘 다시 생성
```

앱 빌드와 릴리스는 [`apps/mobile/README.md`](apps/mobile/README.md)를 보세요.

## 버전 · 배포

- **버전**: 루트, `@meb/core`, `@meb/web`, `@meb/mobile`(`package.json`과 `app.json`)이 모두 같은 번호를 씁니다. 웹과 앱 화면 하단에 표시됩니다. 스토어 빌드 번호는 `apps/mobile/app.json`의 `ios.buildNumber`, `android.versionCode`입니다.
- **웹 (Vercel)**: `vercel.json`이 웹 워크스페이스만 설치·빌드하고 `apps/web/dist`를 배포합니다. `apps/mobile`, `tools`만 바뀐 커밋은 빌드를 건너뜁니다(`ignoreCommand`). `packages/core`가 바뀌면 웹도 다시 배포됩니다.
- **앱**: [GitHub Releases](https://github.com/dongjay00/middle-earth-battle/releases/latest)에 안드로이드 APK와 iOS용 서명 안 된 IPA(사이드로딩용)를 올립니다.

## 모드

- **스토리**: 15개 장으로 이루어져 있습니다. 『호빗』 5장(트롤 숲, 고블린 소굴, 어둠숲의 거미, 스마우그, 다섯 군대의 전투)과 『반지의 제왕』 10장(고분구릉, 바람마루, 모리아, 아몬 헨, 헬름 협곡, 아이센가드의 몰락, 쉴로브의 굴, 펠렌노르, 검은 문, 운명의 산)입니다. 장마다 대사, 보스, 특수 규칙, 버티기 승리 조건이 있습니다.
- **1인 대전**: 6개 진영(곤도르·로한 / 요정 / 모르도르 / 아이센가드 / 에레보르 / 샤이어)에서 각각 영웅 2명 중 하나를 고릅니다. 기본 덱이나 직접 만든 덱으로, 상대 진영·영웅·난이도·선공·시작 체력(20/30/40)을 정해 AI와 대전합니다.
- **덱 편집기**: 진영 카드와 중립 카드로 30장 덱을 만들어 브라우저에 저장합니다. 같은 카드는 2장, 전설 카드는 1장까지 넣을 수 있습니다.
- **온라인 대전**: 추후 개발 예정입니다. 엔진이 결정론적인 순수 함수(시드 RNG)로 짜여 있어서, 같은 모듈을 서버에서 판정용으로 그대로 쓸 수 있습니다.

## 고유 시스템

| 이름 | 설명 |
|---|---|
| 희망 | 매 턴 1씩 늘어나는 자원입니다(최대 10). |
| 타락 | 반지·사우론 관련 카드로 쌓입니다. 10에 도달하면 영웅이 8의 피해를 받고 0으로 돌아갑니다. |
| 지형 | 몇 턴 동안 지속되며 전장 규칙을 바꿉니다(헬름 협곡, 로슬로리엔, 바랏두르 등). |
| 키워드 | 방패벽 · 돌격 · 기습 · 가호 · 은신 · 모르굴 독 · 발굴(덱에서 가장 비싼 카드를 뽑음) · 대열(놓는 자리에 따라 효과가 달라짐: 양옆 하수인, 두 하수인 사이, 맨 끝) |

## 코드 위치

```
packages/core/src/engine/   규칙 엔진(types, ops, engine), 카드 정의(cards.ts, cards2.ts, 대열 카드 cards3.ts), 덱(decks.ts), 덱 규칙(deckrules.ts)
packages/core/src/ai/       AI(평가 함수 + 빔 탐색)
packages/core/src/story/    스토리 장, 대사, 스크립트 규칙
packages/core/tests/        규칙 명세 테스트, AI 대 AI 밸런스 시뮬레이션, 재생 기록
apps/web/src/ui/            웹 화면, 전투 연출(GSAP + 캔버스 파티클), 효과음 및 음악(WebAudio 합성)
apps/web/public/art/        카드 그림(퍼블릭 도메인)과 credits.json
apps/mobile/src/            앱 화면(React Native)과 Skia로 그리는 전장
```

## 테스트 (규칙 명세)

`npm test`로 전체를 실행합니다. `packages/core/tests/spec/`의 테스트는 게임 규칙의 명세 역할을 하며, 설명은 모두 한글로 적혀 있습니다.

| 파일 | 내용 |
|---|---|
| `01-setup-and-turns` | 게임 시작, 선후공, 희망, 드로우·탈진, 손패 10장·전장 7칸 제한, 승패, 결정론 |
| `02-combat-and-keywords` | 공격 규칙, 방패벽·돌격·기습·가호·은신·모르굴 독·기절 |
| `03-corruption-locations-heroes` | 타락, 지형 지속 시간, 영웅 능력 14종, 죽음 처리 순서 |
| `04~06-cards-*`, `09-expansion` | 카드 180종(수집 145 + 토큰 18 + 스토리 전용 17)의 효과, 발굴, 덱 규칙, 새 장의 스크립트 |
| `10-formation` | 대열: 놓는 위치(pos), 양옆 판정, 사이·맨 끝 조건, 유언 시 빈자리의 이웃, AI가 모든 자리를 후보로 보는지 |
| `07-story` | 스토리 15장의 데이터, 버티기 승리 조건, 스크립트 이벤트 |
| `08-replay` | 기록된 대국 재생(플랫폼 간 일치 검증) |
| `apps/web/tests/art-check` | 모든 카드·영웅·장의 그림 파일이 웹에 있는지 |

`packages/core/tests/helpers.ts`의 `arena()`, `put()`, `play()`로 원하는 상황을 바로 만들 수 있습니다.

**다른 플랫폼으로 옮길 때:** `packages/core/tests/fixtures/replays.json`에는 "설정 + 시드 + 행동 목록 → 최종 상태 요약"이 기록되어 있습니다. 다른 언어로 엔진을 새로 구현했다면 같은 행동을 재생해 결과가 같은지 비교하면 됩니다. 이때 난수(mulberry32)와 uid를 매기는 순서까지 같아야 합니다. 규칙을 의도적으로 바꿨다면 `UPDATE_REPLAYS=1 npx vitest run tests/spec/08-replay.test.ts` (packages/core에서)로 기록을 다시 만듭니다.

## 그림 출처

모든 카드 그림은 위키미디어 커먼즈의 **퍼블릭 도메인** 작품입니다. 귀스타브 도레, 아서 래컴, 하워드 파일, 랜돌프 콜더컷, 욘 바우에르, 테오도르 키텔센, 존 마틴, 토머스 콜, 알베르트 비어슈타트 등의 작품을 썼습니다. 스토리 지도는 Ian Alexander의 「Sketch Map of Middle-earth」(CC BY-SA 4.0)를 바탕으로 원본 글자를 지우고 고지도풍으로 다시 그린 뒤 한글 지명을 넣었습니다. 지도를 고치려면 `src/ui/MapArt.tsx`를 수정한 뒤 `#mapexport` 화면을 캡처해 `public/art/map_world.jpg`를 다시 만듭니다. 작품별 출처는 `public/art/credits.json`과 게임 안의 "그림 출처" 화면에서 볼 수 있습니다.

『호빗』과 『반지의 제왕』 속 이름과 이야기에 대한 권리는 톨킨 재단과 각 권리자에게 있습니다. 이 프로젝트는 개인적으로 즐기기 위한 것이며 상업적으로 배포하지 않습니다.
