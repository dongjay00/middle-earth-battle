# 2.0 (Rust)

| 크레이트 | 하는 일 |
| --- | --- |
| `domain` | 게임 규칙, 카드, AI, 스토리, 튜토리얼. 의존성이 없는 순수 Rust |
| `render` | 모든 플랫폼이 함께 쓰는 렌더러 |
| `spike` | 붐비는 전장으로 1.x와 비교하는 렌더러 시험 장면 |

## 규칙 (`domain`)

카드는 `src/content/`에 문구와 효과를 함께 적습니다. 규칙을 바꿀 때는 `tests/spec/`의 명세부터 고칩니다. 테스트 이름이 곧 규칙입니다.

```bash
cargo test -p meb-domain                              # 명세, 1.x와의 일치
cargo run --release -p meb-domain --example bench     # AI와 규칙의 속도
```

`tests/parity.rs`는 1.x 엔진이 둔 대국을 그대로 따라 두며 가능한 수, 사건, 상태를 비교합니다. 2.0에서 규칙을 일부러 바꾸면 이 비교는 더 이상 맞지 않으므로, 그때 `parity.rs`와 기록을 지우고 명세만 남깁니다.

## 렌더러 시험 (`spike`)

```bash
cargo run --release -p meb-spike               # 데스크톱 (--bench: 10초 측정 후 종료)

# 웹 → http://localhost:5320 (?webgl: WebGL 2 강제)
cargo build --release -p meb-spike --lib --target wasm32-unknown-unknown
wasm-bindgen --target web --out-dir crates/spike/web/pkg target/wasm32-unknown-unknown/release/meb_spike.wasm
python3 -m http.server 5320 -d crates/spike/web

# 안드로이드 (1.x 앱과 나란히 설치됨)
cargo ndk -t arm64-v8a -P 29 -o apps/android/app/src/main/jniLibs build --release -p meb-spike --lib
(cd apps/android && ./gradlew assembleRelease)
```

1.x 기준 화면은 `npm run dev`를 켠 뒤 `/bench.html`입니다. 7대7 전장에서 스스로 싸웁니다.
