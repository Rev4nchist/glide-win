use anyhow::{Context, Result, bail, ensure};
use glide_core::coords::Canvas;
use image::{RgbImage, codecs::jpeg::JpegEncoder};
use windows::{
    Win32::{
        Foundation::HMODULE,
        Graphics::{Direct3D::D3D_DRIVER_TYPE_UNKNOWN, Direct3D11::*, Dxgi::*},
    },
    core::Interface,
};

use Common::*;
/// Keep duplication open across turns. On a static desktop DXGI times out
/// instead of returning the same frame, so retain the last encoded frame.
pub struct Capture {
    canvas: Canvas,
    rotation: DXGI_MODE_ROTATION,
    dev: ID3D11Device,
    context: ID3D11DeviceContext,
    dup: IDXGIOutputDuplication,
    last: Option<Vec<u8>>,
}
impl Capture {
    fn new(c: Canvas) -> Result<Self> {
        unsafe {
            let factory: IDXGIFactory1 = CreateDXGIFactory1()?;
            for i in 0.. {
                let Ok(adapter) = factory.EnumAdapters1(i) else {
                    break;
                };
                for j in 0.. {
                    let Ok(out) = adapter.EnumOutputs(j) else {
                        break;
                    };
                    let desc = out.GetDesc()?;
                    let r = desc.DesktopCoordinates;
                    if !desc.AttachedToDesktop.as_bool()
                        || r.left != c.screen.0
                        || r.top != c.screen.1
                    {
                        continue;
                    }
                    let (mut dev, mut context) = (None, None);
                    D3D11CreateDevice(
                        &adapter.cast::<IDXGIAdapter>()?,
                        D3D_DRIVER_TYPE_UNKNOWN,
                        HMODULE::default(),
                        D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                        None,
                        D3D11_SDK_VERSION,
                        Some(&mut dev),
                        None,
                        Some(&mut context),
                    )?;
                    let dev = dev.context("D3D device")?;
                    let context = context.context("D3D context")?;
                    let dup = out.cast::<IDXGIOutput1>()?.DuplicateOutput(&dev)?;

                    return Ok(Self {
                        canvas: c,
                        rotation: desc.Rotation,
                        dev,
                        context,
                        dup,
                        last: None,
                    });
                }
            }
            bail!("no matching DXGI output")
        }
    }
    pub fn jpeg(cache: &mut Option<Self>, c: Canvas) -> Result<Vec<u8>> {
        if cache.as_ref().map(|v| v.canvas) != Some(c) {
            *cache = None;
            *cache = Some(Self::new(c)?)
        }
        let result = cache.as_mut().unwrap().frame(true);
        if result.is_err() {
            *cache = None
        }
        result
    }
    fn frame(&mut self, retry_blank: bool) -> Result<Vec<u8>> {
        let c = self.canvas;
        let (dev, context, dup) = (&self.dev, &self.context, &self.dup);
        unsafe {
            let mut resource = None;
            let mut info = Default::default();
            if let Err(e) = dup.AcquireNextFrame(
                if self.last.is_some() { 16 } else { 800 },
                &mut info,
                &mut resource,
            ) {
                if e.code() == DXGI_ERROR_WAIT_TIMEOUT {
                    if let Some(last) = &self.last {
                        return Ok(last.clone());
                    }
                }
                return Err(e.into());
            }
            let source = resource
                .context("missing desktop frame")?
                .cast::<ID3D11Texture2D>()?;
            let mut d = D3D11_TEXTURE2D_DESC::default();
            source.GetDesc(&mut d);

            let rotated = matches!(
                self.rotation,
                DXGI_MODE_ROTATION_ROTATE90 | DXGI_MODE_ROTATION_ROTATE270
            );
            let (w, h) = if rotated {
                (d.Height, d.Width)
            } else {
                (d.Width, d.Height)
            };
            let hdr = d.Format == DXGI_FORMAT_R16G16B16A16_FLOAT;
            ensure!(
                (w as i32, h as i32) == (c.screen.2, c.screen.3)
                    && (hdr || d.Format == DXGI_FORMAT_B8G8R8A8_UNORM),
                "DXGI mismatch: {}x{} {:?} {:?}, screen {:?}",
                d.Width,
                d.Height,
                self.rotation,
                d.Format,
                c.screen
            );
            d.Usage = D3D11_USAGE_STAGING;
            d.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
            d.BindFlags = 0;
            d.MiscFlags = 0;
            let mut buffer = None;
            dev.CreateTexture2D(&d, None, Some(&mut buffer))?;
            let buffer = buffer.context("missing staging buffer")?;
            context.CopyResource(&buffer, &source);
            dup.ReleaseFrame()?;
            let mut map = D3D11_MAPPED_SUBRESOURCE::default();
            context.Map(&buffer, 0, D3D11_MAP_READ, 0, Some(&mut map))?;
            let img = RgbImage::from_fn(c.width as u32, c.height as u32, |x, y| {
                let x = x * w / c.width as u32;
                let y = y * h / c.height as u32;
                let (sx, sy) = match self.rotation {
                    DXGI_MODE_ROTATION_ROTATE90 => (y, d.Height - 1 - x),
                    DXGI_MODE_ROTATION_ROTATE180 => (d.Width - 1 - x, d.Height - 1 - y),
                    DXGI_MODE_ROTATION_ROTATE270 => (d.Width - 1 - y, x),
                    _ => (x, y),
                };
                // RowPitch includes driver padding. The rotation above keeps
                // both indices inside the mapped source texture.
                let row = map
                    .pData
                    .cast::<u8>()
                    .add(sy as usize * map.RowPitch as usize);
                if hdr {
                    let px = row.cast::<u16>().add(sx as usize * 4);
                    let lut = srgb();
                    image::Rgb([
                        lut[*px as usize],
                        lut[*px.add(1) as usize],
                        lut[*px.add(2) as usize],
                    ])
                } else {
                    let ptr = row.add(sx as usize * 4);
                    image::Rgb([*ptr.add(2), *ptr.add(1), *ptr])
                }
            });
            context.Unmap(&buffer, 0);
            // On some HDR drivers the first acquired resource is all black.
            if retry_blank && self.last.is_none() && img.pixels().all(|p| p == img.get_pixel(0, 0))
            {
                return self.frame(false);
            }
            let mut bytes = vec![];
            JpegEncoder::new_with_quality(&mut bytes, 55).encode_image(&img)?;

            self.last = Some(bytes.clone());
            Ok(bytes)
        }
    }
}
fn srgb() -> &'static [u8] {
    static TABLE: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| {
        (0..=u16::MAX)
            .map(|bits| {
                let v = half::f16::from_bits(bits).to_f32().clamp(0., 1.);
                let encoded = if v <= 0.0031308 {
                    12.92 * v
                } else {
                    1.055 * v.powf(1. / 2.4) - 0.055
                };
                (encoded * 255.).round() as u8
            })
            .collect()
    })
}
