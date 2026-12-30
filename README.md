# Swetha G — Cosmic Portal Portfolio (Rust + WebAssembly)

A bespoke dark editorial portfolio built with **Rust**, **WebAssembly (WASM)**, and a custom **WebGL2 GLSL fragment shader** driving the scroll-reactive *Cosmic Portal Tunnel*.

## Contact Details Wired In
- **Email:** `swetha.g1788@gmail.com`
- **Phone / WhatsApp:** `+91 6281383741` (`916281383741`)
- **LinkedIn:** `https://www.linkedin.com/in/swethag2008`

## Build & Run Commands
1. Install `wasm-pack` (one-time):
   ```bash
   cargo install wasm-pack
   ```
2. Compile Rust + WebGL2 shader to WebAssembly:
   ```bash
   wasm-pack build --target web --out-dir pkg
   ```
3. Serve locally:
   ```bash
   python3 -m http.server 8080
   ```
   Open `http://localhost:8080` in your browser.

## Remaining Assets to Add
- Place your portrait photo at `assets/swetha-g.jpeg`
- Place your resume PDF at `assets/Swetha_G_Resume.pdf`
- GitHub profile is wired to `swethag1788-gif` in `src/config.rs`, `index.html`, and `site.js`. Update these three files if the handle changes.
