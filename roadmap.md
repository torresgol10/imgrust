# Image Service Roadmap

## 🟡 Prioridad Media (Next Steps)

- **GIF/Animated WebP**: Soporte para redimenstionar y optimizar imágenes animadas.
- **SVG Rasterization**: Convertir SVGs a formatos raster (PNG, WebP) on-the-fly.
- **Background Color**: Añadir fondo sólido a imágenes transparentes (útil para convertir PNG a JPEG).
- **Rotate/Flip**: Operaciones de rotación (90/180/270) y espejo (H/V).
- **Sharpen**: Aplicar filtro de nitidez después del redimensionamiento para mejorar calidad visual.
- **Ajustes de Color**: Brillo, Contraste, Saturación.
- **Padding/Trim**: Añadir bordes de color o recortar bordes transparentes automáticamente.
- **Image Info**: Obtener metadatos (formato, tamaño, EXIF, etc.) en JSON.
- **Presets**: Definir atajos con nombre para configuraciones comunes (ej: `/preset:thumbnail/image.jpg`).

## 🟢 Prioridad Baja (Future)

- **Blurhash Generation**: Generar hash compactos para placeholders de carga visual inmediata.
- **Smart Crop II (Object Detection)**: Usar ML ligero para detectar caras o puntos de interés específicos.
- **PDF/Video Thumbnails**: Generar previsualizaciones de documentos PDF o frames de video.
- **Cloud Sources**: Soporte nativo para cargar imágenes desde S3, GCS, Azure Blob con autenticación.
- **Prometheus Metrics**: Exponer métricas de latencia, throughput y uso de caché en `/metrics`.
