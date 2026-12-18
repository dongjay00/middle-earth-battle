# 가운데땅 전투 — 모바일 앱 (iOS · Android)

Expo (SDK 58) + React Native + **Skia**로 그리는 네이티브 앱입니다. 가로 화면 전용입니다.

## 실행

```bash
npm install             # 저장소 루트에서 (모노레포 전체)
npm run mobile          # = apps/mobile에서 npx expo start · i: iOS 시뮬레이터, a: 안드로이드 에뮬레이터 (Expo Go)
```

개발 모드 바로가기 (Expo Go):
- `exp://127.0.0.1:8081/--/?auto=battle&me=gondor&foe=mordor`: 곧바로 대전
- `...?auto=demo&me=elves&foe=dwarves`: 양쪽 모두 AI가 두는 관전 모드 (화면·애니메이션 확인용)
- `...?auto=chapter&ch=helm`: 스토리 장을 AI가 대신 진행 · `?auto=intro&ch=helm`: 대화 장면 · `?auto=story|versus|decks|collection|credits`

## 구조

| 위치 | 내용 |
|---|---|
| `@meb/core` (`packages/core`) | **웹과 공유하는 게임 규칙**. 워크스페이스 패키지로 불러옵니다 (Expo의 Metro가 모노레포를 자동 인식). 규칙 테스트가 앱 규칙도 검증합니다. |
| `src/game/shared.ts` | 공통 규칙 진입점 |
| `src/game/layout.ts` | 화면 배치. 캔버스 높이를 항상 400단위로 두고 너비는 기기에 맞춥니다 (검은 띠 없음, 노치·홈 바 안전 영역 회피). |
| `src/gfx/` | Skia 스프라이트: 카드, 하수인, 영웅, 영웅 능력, 지형, 희망 수정, 효과(숫자·불꽃·투사체) |
| `src/screens/Battle.tsx` | 대전. 엔진 이벤트를 하나씩 재생하며 애니메이션 |
| `src/screens/Menu.tsx` | 타이틀, 1인 대전 설정 |
| `assets/ui/*.webp` | 웹의 SVG 카드 테두리를 3배 해상도 투명 이미지로 뽑은 것 (글자 없음; 글자는 앱이 그림) |
| `assets/art`, `assets/tex`, `assets/fonts` | 퍼블릭 도메인 삽화, 탁자·양피지 텍스처, 나눔명조·Cinzel (OFL) |

## 그래픽 다시 뽑기

웹 카드 디자인을 바꿨다면:

```bash
npm run dev -w @meb/web -- --port 5317         # 웹 (저장소 루트)
sh tools/run-ego.sh tools/export-app-art.mjs apps/mobile/assets/ui
node tools/webp-app-art.mjs
node apps/mobile/scripts/gen-registry.mjs      # 이미지 목록 갱신
```

소리를 바꿨다면 (웹 `src/ui/sound.ts`의 합성 방식을 그대로 렌더링):

```bash
sh tools/run-ego.sh tools/render-app-audio.mjs apps/mobile/assets/sfx
```

## 조작

- 손패를 누르면 카드가 크게 올라오고, 누른 채 옆으로 밀면 손패를 훑어봅니다
- 위로 끌어 전장에 놓기 (하수인은 놓는 자리 사이로 끼워짐, 대상이 필요하면 이어서 대상 터치)
- 내 하수인에서 끌어 공격 대상에 놓기
- 영웅 능력 동전 터치 · 턴 종료 버튼 터치
- 전장의 하수인을 터치하면 카드 확대, 영웅을 터치하면 영웅 능력과 타락·덱 정보

## 기능

웹과 같습니다: 스토리 15장(지도·대화·장별 규칙·진행 저장), 1인 대전(상대 진영·영웅, 난이도, 선공, 체력, 내 덱),
덱 편집기, 카드 도감, 그림 출처, 효과음·배경 음악, 전적. 온라인 대전은 웹과 마찬가지로 다음 단계입니다.

## 설치 파일 (릴리스)

### 안드로이드

[GitHub Releases](https://github.com/dongjay00/middle-earth-battle/releases/latest)에서 `middle-earth-battle-<버전>.apk`를 받습니다.
휴대폰에서 파일을 열면 "출처를 알 수 없는 앱" 설치를 한 번 허용하라고 묻습니다. 64비트(arm64) 기기용입니다.

빌드:

```bash
cd apps/mobile
sh scripts/build-android-release.sh     # → apps/mobile/dist/middle-earth-battle-<버전>.apk
```

서명 키는 저장소 밖 `~/.config/middle-earth-battle/`에 있습니다 (`release.jks`, `keystore.properties`).
**반드시 백업하세요.** 안드로이드는 같은 키로 서명한 APK만 기존 설치 위에 업데이트로 받아 줍니다.

### iOS

릴리스에 **서명 안 된 IPA** (`middle-earth-battle-<버전>-unsigned.ipa`)가 있습니다. 아이폰은 서명되지 않은 앱을 그대로
설치하지 않으므로, AltStore · SideStore · Sideloadly 같은 사이드로딩 도구로 자신의 Apple ID로 서명해 설치합니다.
무료 Apple ID로 설치한 앱은 7일마다 다시 갱신해야 합니다.

빌드 (최초 한 번 `brew install ruby`와 CocoaPods 설치가 필요합니다. 스크립트 머리말 참고):

```bash
cd apps/mobile
sh scripts/build-ios-ipa.sh             # → apps/mobile/dist/middle-earth-battle-<버전>-unsigned.ipa
```

본인 아이폰에 바로 넣으려면: 아이폰을 맥에 연결하고 `npx expo run:ios --device --configuration Release`
(Xcode에서 본인 Apple ID 팀을 고르면 무료로 서명됩니다. 7일 제한 동일).
Apple Developer Program(유료) 계정이 있으면 `npx eas-cli build -p ios` 후 TestFlight로 정식 배포할 수 있습니다.

## 버전

`app.json`의 `version`(저장소 전체가 같은 번호)과 스토어 빌드 번호 `ios.buildNumber`, `android.versionCode`를 함께 올립니다.
