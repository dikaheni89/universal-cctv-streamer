# rstreamer

**Universal CCTV & Video Streaming Engine**  
_Built in Rust • Multiplatform Bindings: Node.js, PHP, Java, WASM, REST_

---

## 🚀 Overview

**rstreamer** is a modular, production-ready video streaming library designed for flexible integration across multiple languages and platforms.  
Easily handle ingest, relay, transcoding, adaptive bitrate, and resource monitoring for RTSP, HLS, DASH, HTTP streams, or video files.

Supports bindings for:
- **Node.js / TypeScript** (napi-rs)
- **Browser / JS / TS** (WASM)
- **Java** (JNI)
- **PHP** (ext-php-rs)
- **REST/gRPC** (Rust REST API Server)
- Any other language via HTTP/REST

---

---

## 🌐 Architecture

### Sequence diagram [<a href="https://mermaid.live/edit#pako:eNqFVm1v4jgQ_iuRV3ufAiFAgESnlVrKqV0t3YhkX3ThPpgwgewGJ3KcFq7qfz_bcV7L3lbUscczjx9m5nF4QWG6B-SgKEmfwyOmTPPvtkTjf-_fa8skBsK0myxL4hCzOCV5ubcBHLJAjn_uqPHhG-wMz9v8U-4-csiPXiAewx-5dFidMwp5bviXDLyQxhlTvh_xEw7EIE5RNvfeDfi_xlGV5TM7Ag3kqEjlaqfmehuTfUwO2id8AapoPt64DwHBWTygJQ1BqcWhCqq4PD4EP0gsPSWl7jantPruB3Bmg-yYVZCC6OrMgOQ8Pcrz2423DsQgPW5p-pwDNcTh2jrdFwkov83K8wMxGIeNu5TOnLHmAX0C2v-Cy5SC5l1yBic-P2UpEWlQQL7nPpAD5LwofGps_LVr3Pu-KzHLHYXnMQr4JMCCcqqtMcEHoNJ1Awm-6Nq6SFicJXBWQT7FJBedQoNmaqyIfMrA-_FsavDBMr66toq62eOMxU8QVBOeUEYxAxnxh3ZbRBHQJsEbyNOChhBUkw61pfvFWK_WxsNnnkQSs7TKkCjypsiZmJTlVxvLlETxISgfhpsUh5hIKAXbz7AoIyU40Tx5usrtcul_DcSgLfEJKDYkhMqd8nxTq1I4LK3bkpMgEPYlpA0GH2SX9m2iefo20ShtgfWCW8bGU7axMPHe7lkaJ9HCwlI2eNfWeJXq-5WtIfxGkTwLdWUaXcqomjyn1zWUXLo2cUbXIph0LfXp9ZHifKmdvmgqEo14uvZGKV17o4CuveryHrrq5a617Mn_Ufhf_D7ua_sqq2Z9lVyzvsax0uVboi1SgmlB5fWvBHniSWxL7Cqx1lafVGurS-itFO8ww0pljRy1wfBK3epgj10S3njlOkxwnt9BxCdCk_wtk2tRnCTOOzAjKwI9ZzT9Cc67kWnN7Z1aDp7jPTs64-zcQ9mVTV1hRBOwIqvGmGJzugh_hxHyHKkyKyaLyIJFjWLuLBiPfocCVYoUk4hzGdUYMLPM0a8wWkjl_aKXl4cuLgedS08vhd2krB0h1KtzweqlRnUhS10qsUpOB7-ukt50iN50hF51gF41oC7wVYs0qWpjyh6ovj_S0YHGe-QwWoCO-BV9wmKJXkTIFvFvcoItcvh0j-nPLdqSVx6TYfJ3mp6qMJoWhyNyIpzkfFVke_6auovxgeLGBQjnu0wLwpAzns0kBnJe0Bk5A3toLyz-mYwno_liOrV1dEGOac6H9mhu2hNzYo7Hpj191dG_8lhzaE5nM-5rz0aWaZr2XEewF6-1dfmLTP4we_0P98D82Q">live editor</a>]

---

## 🧩 Project Structure

```
core/          # Main logic: ingest, relay, transcode, adaptive, config, resource
api/           # Rust API Layer (safe public interface)
napi/          # Node.js/TypeScript binding (NAPI)
wasm/          # WebAssembly/Browser binding
jni/           # Java JNI binding
php_ext/       # PHP extension
rest/          # REST/gRPC server
rstreamer-cli/ # CLI for testing/demo
config/        # Config loader (TOML/YAML/JSON)
```

---

## 🔥 Quick Start

### 1. Clone the Repository

```sh
git clone https://github.com/yourusername/rstreamer.git
cd rstreamer
```

---

### 2. Test the Core Library (Rust CLI)

```sh
cargo run -p rstreamer-cli -- https://test-streams.mux.dev/x36xhzz/x36xhzz.m3u8
# or RTSP:
cargo run -p rstreamer-cli -- rtsp://wowzaec2demo.streamlock.net/vod/mp4:BigBuckBunny_115k.mov
# Show resource usage:
cargo run -p rstreamer-cli -- resource
# Load config:
cargo run -p rstreamer-cli -- config config.toml
```

**Sample `config.toml`:**
```toml
server_port = 8080
default_stream = "https://test-streams.mux.dev/x36xhzz/x36xhzz.m3u8"
log_level = "info"
[[bitrate_profiles]]
name = "720p"
min_bandwidth = 2500
```

---

### 3. Node.js / TypeScript Binding (NAPI)

```sh
cd napi
npm install
npm run build
```

```js
const { ingest_stream } = require('./path/to/built-napi');
ingest_stream("https://test-streams.mux.dev/x36xhzz/x36xhzz.m3u8")
  .then(res => console.log(res));
```

---

### 4. WASM/Browser Binding

```sh
cd wasm
wasm-pack build --target bundler
```

---

### 5. Java (JNI) Binding

See instructions in the `jni/` folder to build the shared lib and JAR.

---

### 6. PHP Extension

```sh
cd php_ext
cargo build --release
```

---

### 7. REST/gRPC Server

```sh
cd rest
cargo run
```

## 🛠️ Contribution

- Fork, PR, or open an issue.

---

## 📦 Publishing

- crates.io (Rust)
- npmjs.com (Node.js/WASM)
- Packagist/PECL (PHP)
- Maven Central (Java)
- Docker Hub (REST server, optional)

---

## ⚖️ License

MIT/Apache-2.0 — Use freely for personal or commercial projects.

---

> _rstreamer: One Engine, Every Language, Universal Streaming_
