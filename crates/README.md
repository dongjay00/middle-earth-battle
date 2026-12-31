# 2.0 (Rust)

| 크레이트 | 하는 일 |
| --- | --- |
| `domain` | 게임 규칙, 카드, AI, 스토리, 튜토리얼. 의존성이 없는 순수 Rust |
| `render` | 모든 플랫폼이 함께 쓰는 렌더러 |
| `app` | 플레이어가 보고 만지는 모든 것(메뉴, 대전, 덱, 도감, 스토리). 창도 GPU도 시계도 없이 테스트 |
| `shell` | 데스크톱, 웹, 안드로이드, iOS 연결부: 화면, 시간, 터치, 소리, 저장 |

## 규칙 (`domain`)

카드는 `src/content/`에 문구와 효과를 함께 적습니다. 규칙을 바꿀 때는 `tests/spec/`의 명세부터 고칩니다. 테스트 이름이 곧 규칙입니다.

```bash
cargo test -p meb-domain                              # 명세, 1.x와의 일치
cargo run --release -p meb-domain --example bench     # AI와 규칙의 속도
```

`tests/parity.rs`는 1.x 엔진이 둔 대국을 그대로 따라 두며 가능한 수, 사건, 상태를 비교합니다. 2.0에서 규칙을 일부러 바꾸면 이 비교는 더 이상 맞지 않으므로, 그때 `parity.rs`와 기록을 지우고 명세만 남깁니다.

## 화면 (`app`)

`tests/battle.rs`와 `tests/menus.rs`가 화면의 명세입니다. 손가락, 마우스, 시간만으로 다루고 보이는 것을 확인합니다.

배치는 두 가지입니다(`src/layout.rs`).

- **PC**(`Layout::desk`): 1.x 웹 화면의 배치. 데스크톱 앱과, 마우스를 쓰는 브라우저
- **모바일**(`Layout::new`): 손가락에 맞춘 배치. 안드로이드·iOS 앱과 모바일 브라우저

브라우저는 `(hover: hover) and (pointer: fine)`으로 구분하고, `?ui=pc`나 `?ui=mobile`로 직접 고를 수 있습니다.

```bash
cargo test --profile fast -p meb-app
cargo run --profile fast -p meb-app --example shots -- target/shots   # GPU 없이 모든 화면을 PNG로
cargo run --profile fast -p meb-app --example shots -- target/pc 1440 810 pc   # PC 배치로
cargo run --profile fast -p meb-app --example late                    # 대전 중에 새로 굽는 그림과 걸리는 시간
```

## 실행 (`shell`)

```bash
cargo run --profile fast -p meb-shell                 # 데스크톱 (인자: decks, story, tutorial, <장 id>, --bench)

# 웹 → http://localhost:5320 (?play=decks처럼 화면 지정, ?webgl: WebGL 2 강제)
crates/shell/web/build.sh && python3 -m http.server 5320 -d target/web

# Vercel은 crates/shell/web/vercel.sh로 같은 것을 만듦

# 안드로이드 (1.x 앱과 나란히 설치됨)
cargo ndk -t arm64-v8a -P 29 -o apps/android/app/src/main/jniLibs build --release -p meb-shell --lib
(cd apps/android && ./gradlew assembleRelease)

# iOS: Xcode에서 apps/ios/MiddleEarthBattle.xcodeproj를 열어 실행하거나, 서명 없는 IPA를 만들어 AltStore·Sideloadly로 설치
apps/ios/build-ipa.sh
```

## 1.x에서 옮겨 오기

2.0이 저장한 것이 아직 없으면 1.x의 덱, 스토리 진행, 전적, 소리 설정을 읽어 옵니다. 1.x의 자료는 지우지 않습니다.
웹은 같은 주소의 `localStorage`, 안드로이드는 `RKStorage` 데이터베이스, iOS는 `RCTAsyncLocalStorage_V1` 폴더입니다. 앱은 1.x와 앱 id가 같아야 하므로 `-Prelease` 빌드에서만 이어집니다.

## 업데이트

앱은 시작할 때 GitHub의 최신 릴리스를 보고, 더 새것이면 메뉴 왼쪽 위에 알립니다(`crates/app/src/update.rs`).
태그는 `v2.0.1` 형식이고, 릴리스에 `.apk`와 `.ipa`가 있어야 합니다.

| | 방식 |
|---|---|
| 웹 | 배포하면 끝 |
| 안드로이드 | 앱 안에서 받아 설치. 같은 키로 서명한 APK만 설치됨. 처음에는 "이 출처 허용"이 필요하고 Play 프로텍트가 막을 수 있음 |
| iOS | 받는 곳을 엶. 서명 안 된 IPA는 스스로 설치할 수 없음 |
| 데스크톱 | 받아서 서명을 확인하고 실행 파일을 바꾼 뒤 다시 시작. 릴리스에 실행 파일과 `.sig`가 함께 없으면 받는 곳을 엶 |

```bash
(cd apps/android && ./gradlew assembleRelease -Prelease)   # 1.x를 잇는 진짜 앱. ~/.config/middle-earth-battle의 키로 서명
crates/shell/desktop/build.sh                              # 이 컴퓨터용 데스크톱 앱 → target/desktop
crates/shell/desktop/collect.sh                            # GitHub가 이 커밋으로 만든 윈도우·리눅스용을 받아 서명
```

데스크톱 업데이트는 `~/.config/middle-earth-battle/update.key`로 서명하고, 앱에는 짝인 공개 키(`crates/shell/desktop/update.pub`)가 들어 있습니다.
이 키를 잃어버리면 이미 설치된 데스크톱 앱은 더는 스스로 업데이트하지 못합니다.
