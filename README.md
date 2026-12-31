<div align="center">
  <img src="docs/icon.png" width="160" alt="금반지 위에 별이 놓인 가운데땅 전투 아이콘">
  <h1>가운데땅 전투</h1>
  <p><b>Battle for Middle-earth</b> · 반지 전쟁의 카드 연대기</p>
  <p><a href="https://middle-earth-battle.vercel.app">웹에서 바로 하기</a> · <a href="https://github.com/dongjay00/middle-earth-battle/releases/latest">앱 내려받기</a></p>
</div>

톨킨의 『호빗』과 『반지의 제왕』에 바치는 **비상업 팬 프로젝트**로, 웹, 안드로이드, iOS, 데스크톱(macOS·Windows·Linux)에서 즐기는 수집형 카드 배틀 게임입니다.

## 설치

[최신 릴리스](https://github.com/dongjay00/middle-earth-battle/releases/latest)에서 기기에 맞는 파일을 받습니다. 웹은 설치 없이 바로 할 수 있습니다.

| 기기 | 파일 | 설치 | 새 버전이 나오면 |
|---|---|---|---|
| Android 10 이상 | `.apk` | 받은 파일을 열어 설치 | 앱 안에서 받아 설치 |
| iPhone (iOS 16 이상) | `-unsigned.ipa` | AltStore, SideStore, Sideloadly로 설치 | 메뉴의 알림에서 받는 곳을 엶 |
| macOS (Apple Silicon) | `-macos-arm64.zip` | 압축을 풀어 실행. 막히면 시스템 설정 → 개인정보 보호 및 보안에서 허용 | 앱 안에서 받아 설치 |
| Windows | `-windows-x64.exe` | 바로 실행 | 앱 안에서 받아 설치 |
| Linux | `-linux-x64` | `chmod +x` 후 실행 | 앱 안에서 받아 설치 |

## 모드

- **튜토리얼**: 고블린 대왕과 싸우며 카드 내기, 공격, 영웅 능력을 차례로 배웁니다.
- **스토리**: 15개 장으로 이루어져 있습니다. 『호빗』 5장(트롤 숲, 고블린 소굴, 어둠숲의 거미, 스마우그, 다섯 군대의 전투)과 『반지의 제왕』 10장(고분구릉, 바람마루, 모리아, 아몬 헨, 헬름 협곡, 아이센가드의 몰락, 쉴로브의 굴, 펠렌노르, 검은 문, 운명의 산)입니다. 장마다 대사, 보스, 특수 규칙, 버티기 승리 조건이 있습니다.
- **1인 대전**: 6개 진영(곤도르·로한 / 요정 / 모르도르 / 아이센가드 / 에레보르 / 샤이어)에서 각각 영웅 2명 중 하나를 고릅니다. 기본 덱이나 직접 만든 덱으로, 상대 진영·영웅·난이도·선공·시작 체력(20/30/40)을 정해 AI와 대전합니다.
- **덱 편집기**: 진영 카드와 중립 카드로 30장 덱을 만들어 기기에 저장합니다. 같은 카드는 2장, 전설 카드는 1장까지 넣을 수 있습니다.
- **카드 도감**: 모을 수 있는 카드 149장을 진영별로 봅니다.
- **온라인 대전**: 추후 개발 예정입니다. 엔진이 결정론적인 순수 함수(시드 RNG)로 짜여 있어서, 같은 모듈을 서버에서 판정용으로 그대로 쓸 수 있습니다.

## 고유 시스템

| 이름 | 설명 |
|---|---|
| 희망 | 매 턴 1씩 늘어나는 자원입니다(최대 10). |
| 타락 | 반지·사우론 관련 카드로 쌓입니다. 10에 도달하면 영웅이 8의 피해를 받고 0으로 돌아갑니다. |
| 지형 | 몇 턴 동안 지속되며 전장 규칙을 바꿉니다(헬름 협곡, 로슬로리엔, 바랏두르 등). |
| 키워드 | 방패벽 · 돌격 · 기습 · 가호 · 은신 · 모르굴 독 · 발굴(덱에서 가장 비싼 카드를 뽑음) · 대열(놓는 자리에 따라 효과가 달라짐: 양옆 하수인, 두 하수인 사이, 맨 끝) |

## 화면

- **PC**: 데스크톱 앱과 마우스를 쓰는 브라우저. 카드나 하수인에 마우스를 올리면 크게 보이고, 덱 편집기에서는 오른쪽 클릭으로 크게 봅니다.
- **모바일**: 안드로이드·iOS 앱과 모바일 브라우저. 손가락에 맞춘 배치이고, 가로로 돌려서 합니다.

브라우저는 자동으로 구분합니다. 주소에 `?ui=pc`나 `?ui=mobile`을 붙여 직접 고를 수도 있습니다.

## 개발

2.0부터 게임은 Rust로 만들고, 플랫폼마다 얇은 껍데기만 둡니다.

```
crates/
  domain/    게임 규칙: 엔진, AI, 스토리, 덱 규칙 + 한글 명세 테스트
  render/    그리기 (wgpu)
  app/       화면: 메뉴, 대전, 덱 편집기, 도감, 스토리 + 화면 명세 테스트
  shell/     데스크톱 앱, 웹 페이지, 안드로이드·iOS 연결부
apps/
  android/   안드로이드 앱 (Kotlin)
  ios/       iOS 앱 (Swift)
  mobile/assets/   모든 플랫폼이 함께 쓰는 그림, 글꼴, 소리
```

```bash
cargo run --profile fast -p meb-shell      # 데스크톱
cargo test --workspace --profile fast      # 규칙과 화면 테스트
```

테스트가 곧 명세이며 설명은 한글로 적혀 있습니다. 규칙은 `crates/domain/tests/spec/`, 화면은 `crates/app/tests/`에 있습니다. 웹, 안드로이드, iOS를 만드는 방법과 자동 업데이트는 [`crates/README.md`](crates/README.md)를 보세요.

## 버전 · 배포

- **버전**: `Cargo.toml` 한 곳에만 씁니다. 화면 하단과 모든 앱의 버전, 빌드 번호(2.1.3 → 20103)가 여기서 나옵니다.
- **웹 (Vercel)**: `main`에 올리면 `crates/shell/web/vercel.sh`로 만들어 배포합니다.
- **앱**: `tools/release.sh`가 모든 파일을 만들고 서명해 `target/dist`에 모읍니다. 이것을 [GitHub Releases](https://github.com/dongjay00/middle-earth-battle/releases/latest)에 `v2.0.1` 형식의 태그로 올리면 설치된 앱들이 새 버전을 알립니다.

## 1.x (TypeScript)

`apps/web`, `apps/mobile`, `packages/core`에 남아 있습니다. 규칙이 1.x와 같은지 비교하는 테스트의 기준이며, 더는 배포하지 않습니다.

<details>
<summary>1.x의 코드 위치와 테스트</summary>

`npm install`로 준비합니다.

**코드 위치**

```
packages/core/src/engine/   규칙 엔진(types, ops, engine), 카드 정의(cards.ts, cards2.ts, 대열 카드 cards3.ts), 덱(decks.ts), 덱 규칙(deckrules.ts)
packages/core/src/ai/       AI(평가 함수 + 빔 탐색)
packages/core/src/story/    스토리 장, 대사, 스크립트 규칙
packages/core/tests/        규칙 명세 테스트, AI 대 AI 밸런스 시뮬레이션, 재생 기록
apps/web/src/ui/            웹 화면, 전투 연출(GSAP + 캔버스 파티클), 효과음 및 음악(WebAudio 합성)
apps/web/public/art/        카드 그림(퍼블릭 도메인)과 credits.json
apps/mobile/src/            앱 화면(React Native)과 Skia로 그리는 전장
```

**테스트**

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

</details>

## 그림 출처

모든 카드 그림은 위키미디어 커먼즈의 **퍼블릭 도메인** 작품입니다. 귀스타브 도레, 아서 래컴, 하워드 파일, 랜돌프 콜더컷, 욘 바우에르, 테오도르 키텔센, 존 마틴, 토머스 콜, 알베르트 비어슈타트 등의 작품을 썼습니다. 스토리 지도는 Ian Alexander의 「Sketch Map of Middle-earth」(CC BY-SA 4.0)를 바탕으로 원본 글자를 지우고 고지도풍으로 다시 그린 뒤 한글 지명을 넣었습니다. 지도를 고치려면 `apps/web/src/ui/MapArt.tsx`를 수정한 뒤 `#mapexport` 화면을 캡처해 `apps/web/public/art/map_world.jpg`와 `apps/mobile/assets/art/map_world.jpg`를 다시 만듭니다. 작품별 출처는 `apps/mobile/assets/art/credits.json`과 게임 안의 "그림 출처" 화면에서 볼 수 있습니다.

『호빗』과 『반지의 제왕』 속 이름과 이야기에 대한 권리는 톨킨 재단과 각 권리자에게 있습니다. 이 프로젝트는 개인적으로 즐기기 위한 것이며 상업적으로 배포하지 않습니다.
