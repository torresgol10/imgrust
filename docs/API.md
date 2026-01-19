# 📖 Image Service API Documentation

Complete reference for all available parameters and usage examples.

---

## 🔗 Endpoint

```
GET /process
```

All image transformations are done via query parameters on this single endpoint.

---

## 📦 Parameters

### Core Parameters

| Parameter | Type | Required | Default | Description |
|-----------|------|----------|---------|-------------|
| `url` | string | ✅ Yes | - | Source image URL (must be URL-encoded) |
| `w` | integer | No | - | Target width in pixels |
| `h` | integer | No | - | Target height in pixels |
| `q` | integer | No | `80` | Output quality (1-100) |
| `format` | string | No | Auto | Output format: `webp`, `avif`, `png`, `jpg`/`jpeg` |

### Crop Parameters

| Parameter | Type | Default | Description |
|-----------|------|---------|-------------|
| `crop` | boolean | `false` | Enable crop mode (requires both `w` and `h`) |
| `gravity` | string | `center` | Anchor point for cropping |

**Gravity Values:**

| Value | Aliases | Description |
|-------|---------|-------------|
| `center` | `c`, `ce` | Center of image |
| `north` | `n`, `top` | Top center |
| `south` | `s`, `bottom` | Bottom center |
| `east` | `e`, `right` | Right center |
| `west` | `w`, `left` | Left center |
| `northeast` | `ne`, `topright` | Top right corner |
| `northwest` | `nw`, `topleft` | Top left corner |
| `southeast` | `se`, `bottomright` | Bottom right corner |
| `southwest` | `sw`, `bottomleft` | Bottom left corner |

### Effects

| Parameter | Type | Range | Description |
|-----------|------|-------|-------------|
| `blur` | float | 0.1 - 100.0 | Gaussian blur sigma |

### Watermark Parameters

| Parameter | Type | Default | Description |
|-----------|------|---------|-------------|
| `wm_url` | string | - | Watermark image URL |
| `wm_opacity` | float | `1.0` | Opacity (0.0 - 1.0) |
| `wm_gravity` | string | `southeast` | Position (same values as crop gravity) |
| `wm_scale` | float | - | Scale relative to main image (e.g., `0.2` = 20%) |
| `wm_padding` | integer | `10` | Padding from edges in pixels |

---

## 🔄 Resize Behavior

### Width Only (`w`)
Resizes image to specified width, maintaining aspect ratio.
```
/process?url=...&w=800
```

### Height Only (`h`)
Resizes image to specified height, maintaining aspect ratio.
```
/process?url=...&h=600
```

### Width + Height without Crop
Stretches image to exact dimensions (may distort aspect ratio).
```
/process?url=...&w=800&h=600
```

### Width + Height with Crop
Resizes to cover, then crops to exact dimensions (like CSS `object-fit: cover`).
```
/process?url=...&w=800&h=600&crop=true&gravity=center
```

---

## 🎨 Format Selection

### Explicit Format
```
/process?url=...&format=avif
```

### Auto-Detection (Default)
When `format` is not specified, the service automatically selects based on the `Accept` header:

| Browser Support | Selected Format |
|-----------------|-----------------|
| WebP supported | WebP (fast, good compression) |
| Only AVIF | AVIF (slower, best compression) |
| Neither | JPEG (maximum compatibility) |

---

## 📐 Examples

### Basic Resize
```
/process?url=https://example.com/photo.jpg&w=400
```

### Square Thumbnail with Crop
```
/process?url=https://example.com/photo.jpg&w=200&h=200&crop=true&gravity=center
```

### High Quality AVIF
```
/process?url=https://example.com/photo.jpg&w=1200&format=avif&q=90
```

### Blurred Background
```
/process?url=https://example.com/photo.jpg&w=1920&blur=15
```

### Image with Watermark
```
/process?url=https://example.com/photo.jpg&w=800&wm_url=https://example.com/logo.png&wm_opacity=0.5&wm_gravity=southeast&wm_padding=20
```

### Scaled Watermark
```
/process?url=...&wm_url=...&wm_scale=0.15&wm_gravity=center
```

### SVG to PNG
```
/process?url=https://example.com/icon.svg&w=512&format=png
```

### Crop for Social Media (Twitter Card)
```
/process?url=...&w=1200&h=630&crop=true&gravity=center&format=webp&q=85
```

### Crop for Instagram Square
```
/process?url=...&w=1080&h=1080&crop=true&gravity=center
```

---

## ⚡ Caching

### Browser Caching
- **ETag**: Each processed image has a unique ETag based on content
- **304 Not Modified**: Returns empty body if client already has the cached version
- **Cache-Control**: `public, max-age=31536000, immutable` (1 year)

### CDN Caching
- **Vary: Accept**: CDNs cache different formats separately based on browser support

### Server-Side Caching
- Source images and watermarks are cached in-memory (LRU) to minimize repeated downloads

---

## 🔒 URL Signing (Security)

When `IMGSVC_KEY` and `IMGSVC_SALT` are configured, all requests must include a valid HMAC-SHA256 signature.

### Environment Variables

| Variable | Description |
|----------|-------------|
| `IMGSVC_KEY` | Hex-encoded signing key |
| `IMGSVC_SALT` | Hex-encoded salt |
| `IMGSVC_INSECURE` | Set to `true` to disable (development only) |

---

## 🖼️ Supported Formats

### Input Formats
- JPEG, PNG, GIF, WebP, AVIF
- SVG (automatically rasterized)

### Output Formats
| Format | MIME Type | Notes |
|--------|-----------|-------|
| `webp` | image/webp | Recommended, fast encoding |
| `avif` | image/avif | Best compression, slower |
| `png` | image/png | Lossless, larger files |
| `jpg`/`jpeg` | image/jpeg | Universal compatibility |

---

## ❗ Error Responses

| Status | Description |
|--------|-------------|
| 400 | Missing or invalid parameters |
| 404 | Source image not found |
| 500 | Processing error |
| 503 | Server overloaded |
