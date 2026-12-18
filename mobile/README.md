# 가운데땅 전투 — 모바일 앱 (iOS · Android)

Expo (SDK 58) + React Native + **Skia**로 그리는 네이티브 앱입니다. 가로 화면 전용입니다.

## 실행

```bash
cd mobile
npm install
npx expo start          # i: iOS 시뮬레이터, a: 안드로이드 에뮬레이터 (Expo Go)
```

개발 모드 바로가기 (Expo Go):
- `exp://127.0.0.1:8081/--/?auto=battle&me=gondor&foe=mordor`: 곧바로 대전
- `...?auto=demo&me=elves&foe=dwarves`: 양쪽 모두 AI가 두는 관전 모드 (화면·애니메이션 확인용)

## 구조

| 위치 | 내용 |
|---|---|
| `../src/engine`, `../src/ai`, `../src/story` | **웹과 공유하는 게임 규칙**. 복사하지 않고 Metro `watchFolders`로 직접 불러옵니다. 웹의 규칙 테스트 329개가 앱 규칙도 검증합니다. |
| `src/game/shared.ts` | 공유 엔진 진입점 |
| `src/game/layout.ts` | 화면 배치. 캔버스 높이를 항상 400단위로 두고 너비는 기기에 맞춥니다 (검은 띠 없음, 노치·홈 바 안전 영역 회피). |
| `src/gfx/` | Skia 스프라이트: 카드, 하수인, 영웅, 영웅 능력, 지형, 희망 수정, 효과(숫자·불꽃·투사체) |
| `src/screens/Battle.tsx` | 대전. 엔진 이벤트를 하나씩 재생하며 애니메이션 |
| `src/screens/Menu.tsx` | 타이틀, 1인 대전 설정 |
| `assets/ui/*.webp` | 웹의 SVG 카드 테두리를 3배 해상도 투명 이미지로 뽑은 것 (글자 없음; 글자는 앱이 그림) |
| `assets/art`, `assets/tex`, `assets/fonts` | 퍼블릭 도메인 삽화, 탁자·양피지 텍스처, 나눔명조·Cinzel (OFL) |

## 그래픽 다시 뽑기

웹 카드 디자인을 바꿨다면:

```bash
npm run dev                                   # 웹 (프로젝트 루트, 포트 5317)
sh scripts/run-ego.sh scripts/export-app-art.mjs mobile/assets/ui
node scripts/webp-app-art.mjs
node mobile/scripts/gen-registry.mjs          # 이미지 목록 갱신
```

## 조작

- 손패를 끌어 전장에 놓기 (하수인은 놓는 자리 사이로 끼워짐, 대상이 필요하면 이어서 대상 터치)
- 손패를 짧게 터치하면 크게 보기
- 내 하수인에서 끌어 공격 대상에 놓기
- 영웅 능력 동전 터치 · 턴 종료 버튼 터치
- 전장의 하수인을 터치하면 카드 확대

## 1단계 범위

메뉴 → 1인 대전(진영·영웅·난이도) → 대전 전체. 스토리, 카드 도감, 덱 편집기, 사운드는 다음 단계입니다.
