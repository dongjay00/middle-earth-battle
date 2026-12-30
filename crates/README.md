# 2.0 (Rust) — 1단계: 렌더러 시험

`render`는 모든 플랫폼이 함께 쓰는 렌더러, `spike`는 붐비는 전장으로 1.x와 비교하는 시험용 장면입니다.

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
