# 🖼️ Rust Image Service

High-performance, secure image processing service written in Rust. Built for speed and efficiency.

## ✨ Features

- **🚀 High Performance**: Built with Rust, utilizing async I/O and CPU offloading.
- **🖼️ Format Conversion**: Auto-converts to WebP/AVIF based on `Accept` header.
- **📐 Smart Resizing**: Resize, crop, and smart gravity (center, north, southeast, etc.).
- **💧 Watermarking**: Overlay images with opacity, positioning, and scaling.
- **🌫️ Effects**: Gaussian blur.
- **🔒 Secure**: HMAC-SHA256 URL signing to prevent abuse.
- **⚡ Caching**:
    - **Browser**: ETag/304 Not Modified support.
    - **Server**: In-memory LRU cache for source images and watermarks to minimize downloads.
- **📦 SVG Support**: Automatic rasterization of SVG source images.

## 🛠️ Installation & Running

### Using Docker (Recommended)

```bash
# Build and run
docker-compose up --build

# Or manually
docker build -t image-service .
docker run -p 3000:3000 -e IMGSVC_INSECURE=true image-service
```

### From Source

Requires Rust 1.81+

```bash
cargo run --release
```

## ⚙️ Configuration

| Environment Variable | Description | Default |
|----------------------|-------------|---------|
| `PORT` | Service port | `3000` |
| `IMGSVC_KEY` | Hex-encoded key for URL signing | - |
| `IMGSVC_SALT` | Hex-encoded salt for URL signing | - |
| `IMGSVC_INSECURE` | Set to `true` to disable signature checking | `false` |
| `RUST_LOG` | Log level (info, debug, error) | `info` |

## 🔗 API Usage

Base URL: `http://localhost:3000/process`

### Parameters

| Param | Description | Example |
|-------|-------------|---------|
| `url` | Source Image URL (required) | `https://example.com/img.jpg` |
| `w` | Target Width | `300` |
| `h` | Target Height | `200` |
| `q` | Quality (1-100) | `80` |
| `format`| Output format (webp, avif, png, jpeg) | `webp` |
| `crop` | Enable exact cropping | `true` |
| `gravity`| Anchor for cropping (center, north, se...)| `center` |
| `blur` | Gaussian blur sigma (0.1 - 100.0) | `5.0` |
| `wm_url` | Watermark Image URL | `https://example.com/logo.png` |
| `wm_opacity`| Watermark Opacity (0.0 - 1.0) | `0.5` |
| `wm_gravity`| Watermark Position | `southeast` |

### Examples

**Resize & Blur:**
```
/process?url=...&w=500&blur=2.0
```

**Smart Crop with Watermark:**
```
/process?url=...&w=300&h=300&crop=true&gravity=center&wm_url=...&wm_gravity=southeast
```

## 🗺️ Roadmap

See [ROADMAP.md](./brain/roadmap.md) for planned features.

## 📄 License

MIT
