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
flowchart TD
    %% Client Applications
    React[React<br/>Web/SSR]
    NodeJS[Node.js<br/>Express/TypeScript]
    Java[Java App]
    PHP[PHP Web]
    Other[Other Clients]
    
    %% Binding Layers
    NAPI[napi-rs<br/>Node/TypeScript Binding]
    JNI[jni<br/>Java Binding]
    PHPEXT[ext-php-rs<br/>PHP Extension]
    WASM[WASM<br/>Browser/Node Module]
    REST[REST/gRPC<br/>API Server]
    
    %% Core System Components
    RTSPIngest[RTSP/RTMP/HTTP<br/>Ingest]
    StreamCore[Stream Manager<br/>Relay, Multiplex]
    Transcoder[Transcoder/Encoder<br/>H264/H265/VP9]
    Adaptive[Adaptive Bitrate<br/>& Buffering]
    Resource[Resource Manager<br/>CPU/MEM/IO Monitor]
    API[Rust API Layer]
    Config[Config/Plugin<br/>Manager]
    
    %% External Sources
    CCTV[CCTV Camera/<br/>Stream Sources]
    
    %% Client to Binding Connections
    React --> NAPI
    React --> WASM
    React --> REST
    NodeJS --> NAPI
    NodeJS --> REST
    Java --> JNI
    Java --> REST
    PHP --> PHPEXT
    PHP --> REST
    Other --> REST
    Other --> WASM
    
    %% Binding to API Layer
    NAPI --> API
    JNI --> API
    PHPEXT --> API
    WASM --> API
    REST --> API
    
    %% API Layer to Core Components
    API --> RTSPIngest
    API --> StreamCore
    API --> Transcoder
    API --> Adaptive
    API --> Resource
    API --> Config
    
    %% Core System Flow
    RTSPIngest --> StreamCore
    StreamCore --> Transcoder
    Transcoder --> Adaptive
    Adaptive --> Resource
    
    %% Configuration Management
    Config --> StreamCore
    Config --> Transcoder
    Config --> Adaptive
    
    %% External Data Source
    CCTV -.-> RTSPIngest
    
    %% Styling
    classDef clientApps fill:#e1f5fe,stroke:#01579b,stroke-width:2px
    classDef bindings fill:#f3e5f5,stroke:#4a148c,stroke-width:2px
    classDef coreSystem fill:#e8f5e8,stroke:#1b5e20,stroke-width:2px
    classDef external fill:#fff3e0,stroke:#e65100,stroke-width:2px
    
    class React,NodeJS,Java,PHP,Other clientApps
    class NAPI,JNI,PHPEXT,WASM,REST bindings
    class RTSPIngest,StreamCore,Transcoder,Adaptive,Resource,API,Config coreSystem
    class CCTV external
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
git clone https://github.com/dikaheni89/universal-cctv-streamer.git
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
