# reproduce wasm-bindgen 4716

Steps:

```
RUSTFLAGS=-Ctarget-cpu=mvp cargo build --target wasm32-unknown-unknown

wasm-bindgen --target web --out-dir pkg ./target/wasm32-unknown-unknown/debug/wbg-extern-fail.wasm
```
