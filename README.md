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

## 🌐 Architecture

```mermaid
sequenceDiagram
Alice->>John: Hello John, how are you?
loop HealthCheck
    John->>John: Fight against hypochondria
end
Note right of John: Rational thoughts!
John-->>Alice: Great!
John->>Bob: How about you?
Bob-->>John: Jolly good!
```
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
