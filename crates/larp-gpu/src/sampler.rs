//! Samplers as the host describes them, from the console's sampler
//! description (`CreateSamplerX`), which names the hardware's sampler
//! fields. (Immediate samplers in shader code come decoded with the
//! translation.)

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

use windows::Win32::Graphics::Direct3D12::*;

/// The fields both forms share.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Fields {
    /// Point 0, bilinear 1, anisotropic point 2, anisotropic bilinear 3.
    mag: u32,
    min: u32,
    /// None 0, point 1, linear 2.
    mip: u32,
    /// Plain 0, minimum 1, maximum 2.
    mode: u32,
    /// Host address modes.
    address: [u32; 3],
    anisotropy: u32,
    /// Host comparison function.
    compare: u32,
    min_lod: f32,
    max_lod: f32,
    /// LOD bias, then secondary bias.
    bias: [f32; 2],
    border: [f32; 4],
}

impl Fields {
    /// Converts console sampler fields into a sanitized D3D12 descriptor.
    ///
    /// `aniso_point_mip`: whether the host supports anisotropic filtering
    /// with point mips ([`aniso_point_mip`]).
    fn host(&self, aniso_point_mip: bool) -> D3D12_SAMPLER_DESC {
        self.host_with_upscale(aniso_point_mip, active_upscaler_scale())
    }

    fn host_with_upscale(
        &self,
        aniso_point_mip: bool,
        upscaler_scale: Option<f32>,
    ) -> D3D12_SAMPLER_DESC {
        self.host_with(aniso_point_mip, upscaler_scale, upscaler_bias(), aniso16())
    }

    /// [`Self::host_with_upscale`] with this run's options given, so that the
    /// tests do not depend on the process's settings.
    fn host_with(
        &self,
        aniso_point_mip: bool,
        upscaler_scale: Option<f32>,
        bias: UpscalerBias,
        aniso16: bool,
    ) -> D3D12_SAMPLER_DESC {
        let linear = |f: u32| u32::from(f == 1 || f == 3);
        // Anisotropic point with one tap reads one texel: a point sampler.
        // As an anisotropic one the host would smooth it. Taken when the 16x
        // filtering is asked for so that raising does not smooth it
        // (larp-more-better); without it the title's own translation stays.
        let one_tap = aniso16 && self.mag == 2 && self.min == 2 && self.anisotropy <= 1;
        let aniso = !one_tap && (self.mag >= 2 || self.min >= 2);
        // The console compares when the instruction says so, with the
        // sampler's function; the host needs a comparison sampler for that.
        // A sampler given a real test (less ... greater-or-equal) is one;
        // never, always and none are plain samplers.
        const LESS: u32 = 2;
        const GREATER_EQUAL: u32 = 7;
        let compares = (LESS..=GREATER_EQUAL).contains(&self.compare);
        let reduction = match self.mode {
            1 => 2,
            2 => 3,
            _ => u32::from(compares),
        };
        let filter = if aniso {
            // Anisotropic with point mips where the host supports it
            // (`D3D12_OPTIONS19::AnisoFilterWithPointMipSupported`); else
            // with linear mips (`0x55`), the nearest legal filter.
            0x54 | u32::from(self.mip == 2 || !aniso_point_mip)
        } else {
            linear(self.min) << 4 | linear(self.mag) << 2 | u32::from(self.mip == 2)
        };
        // The filter as the host is given it, reduction type included: only
        // `D3D12_FILTER_ANISOTROPIC` (0x55) is raised to 16x below, not the
        // comparison or minimum and maximum ones.
        let filter = reduction << 7 | filter;
        let min_lod = finite_lod(self.min_lod, 0.0);
        // Without a mip filter the console clamps sampling to `min_lod`.
        let max_lod = if self.mip == 0 {
            min_lod
        } else {
            finite_lod(self.max_lod, min_lod).max(min_lod)
        };
        // Filtered mipped samplers under active DLSS receive
        // `log2(render / output) - 1.0` in the console's secondary bias word,
        // which overshoots Nyquist by a full mip even at 1.0x (DLAA) because
        // host descriptors cannot apply RDNA2 per-view `PERF_MOD` scaling.
        // Cap negative secondary bias at `log2(scale)` (at most `0.0`) to
        // stop distant water / grazing-angle specular aliasing while keeping
        // primary material bias and non-filtered samplers untouched.
        // Note: existing descriptors are only rewritten when recreated, so
        // switching to or from DLSS at the same scale is complete only after
        // a restart (or descriptor recreation).
        // Above 4K, `dlss_scale()` is the requested scale; `lit_scale` may
        // clamp the actual render size slightly lower.
        let filtered_mipped = reduction == 0
            && self.mip != 0
            && min_lod < max_lod
            && (aniso || linear(self.min) != 0 || linear(self.mag) != 0);
        // Word 12 through the option (`texture_sharpness`): sharp as the
        // title gives it, soft one level up (never above 0), off none.
        let secondary = bias.of(self.bias[1]);
        let secondary = if filtered_mipped
            && secondary.is_finite()
            && secondary < 0.0
            && let Some(floor) = nyquist_secondary_floor(upscaler_scale)
        {
            secondary.max(floor)
        } else {
            secondary
        };
        D3D12_SAMPLER_DESC {
            Filter: D3D12_FILTER(filter as i32),
            AddressU: address_mode(self.address[0]),
            AddressV: address_mode(self.address[1]),
            AddressW: address_mode(self.address[2]),
            // Both bias words add, as an immediate sampler's two fields do.
            // A title may set either alone: an upscaler's bias can sit in
            // the secondary word with the first at zero. The secondary word
            // is not first clamped to the range of the hardware's 6-bit
            // signed 1.4 field ([-2.0, 1.9375]), so aggressive upscaling
            // modes such as Ultra Performance (`log2(1/3) - 1`) keep their
            // full bias within D3D12's range when no attenuation applies.
            MipLODBias: larp_shader::emit::lod_bias(self.bias[0], secondary),
            MaxAnisotropy: if aniso {
                ratio(filter, self.anisotropy.clamp(1, 16), aniso16)
            } else {
                1
            },
            ComparisonFunc: if reduction == 1 {
                comparison_func(self.compare)
            } else {
                D3D12_COMPARISON_FUNC_NEVER
            },
            BorderColor: self.border.map(border_component),
            MinLOD: min_lod,
            MaxLOD: max_lod,
        }
    }
}

/// What becomes of the bias the title sets for its upscaler: the second LOD
/// bias word of its samplers (word 12), chosen with the option
/// `texture_sharpness` or `LARP_SECONDARY_MIP_BIAS`.
///
/// The title leaves the primary bias (word 11) at 0 and writes
/// `log2(render / output) - 1` into word 12 of its numbered material
/// samplers, the NVIDIA-recommended bias for DLSS, with every upscaler.
/// Samplers its code makes for post-processing carry 0, and so does a
/// `manual_mip_bias`: word 12 never stacks on another bias.
///
/// Ported from VODKA `951d032` (GPL-3.0-or-later), where `soft` was a
/// separate option (`LARP_SECONDARY_MIP_BIAS`). This tree always applied
/// word 12 with the upscaler's Nyquist floor, which is `sharp` here: the
/// default is `sharp`, the same as the VODKA commit.
///
/// The numbers are the option's (`larp_game::settings`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
enum UpscalerBias {
    /// Word 12 as the title gives it.
    Sharp = 0,
    /// One level softer and never above 0, which is `log2(render / output)`:
    /// the level the output size calls for. Fine repeating textures (metal
    /// grating, woven fabric) shimmer less.
    Soft = 1,
    /// Word 12 ignored, the primary bias alone: what the title asked for
    /// before the toggles.
    Off = 2,
}

/// The mode unless another is asked for: the title's own bias, as this tree
/// has always given it.
const DEFAULT_UPSCALER_BIAS: UpscalerBias = UpscalerBias::Sharp;

/// The mode [`ask_texture_sharpness`] was given last.
static ASKED: AtomicU8 = AtomicU8::new(DEFAULT_UPSCALER_BIAS as u8);

/// Chooses how much of the title's upscaler bias its textures get: 0 all of
/// it, 1 one level less, 2 none. Given by `larp_hle::settings` when it loads,
/// before the title runs. Read once, with the first sampler, so a later call
/// changes nothing until the next start.
pub fn ask_texture_sharpness(mode: u32) {
    ASKED.store(UpscalerBias::from_number(mode) as u8, Ordering::Relaxed);
}

/// The number [`ask_texture_sharpness`] takes for a word of
/// `LARP_SECONDARY_MIP_BIAS`. `None`: it names no mode.
pub fn parse_texture_sharpness(word: &str) -> Option<u32> {
    UpscalerBias::parse(word).map(|mode| mode as u32)
}

impl UpscalerBias {
    /// The mode a value names, with the words the switch took when it was on
    /// or off only. `None`: a value that names no mode.
    fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "sharp" | "1" | "on" | "true" | "yes" => Some(Self::Sharp),
            "soft" => Some(Self::Soft),
            "off" | "0" | "false" | "no" => Some(Self::Off),
            _ => None,
        }
    }

    /// The mode of a number, the default for one that is none.
    fn from_number(mode: u32) -> Self {
        match mode {
            0 => Self::Sharp,
            1 => Self::Soft,
            2 => Self::Off,
            _ => DEFAULT_UPSCALER_BIAS,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Sharp => "sharp",
            Self::Soft => "soft",
            Self::Off => "off",
        }
    }

    /// What this mode makes of word 12. Only a negative value is the
    /// upscaler's; a positive one (none was seen) is a sampler's own blur and
    /// is kept whole unless off.
    fn of(self, secondary: f32) -> f32 {
        match self {
            Self::Off => 0.0,
            Self::Sharp => secondary,
            Self::Soft => {
                let given = if secondary.is_finite() { secondary } else { 0.0 };
                if given < 0.0 {
                    // Before any clamp, so that Ultra Performance (-2.585)
                    // gives log2(1/3) and not -1.
                    (given + 1.0).min(0.0)
                } else {
                    given
                }
            }
        }
    }
}

/// The mode for this run, logged once, when the first sampler is made.
fn upscaler_bias() -> UpscalerBias {
    static MODE: OnceLock<UpscalerBias> = OnceLock::new();
    *MODE.get_or_init(|| {
        let mode = UpscalerBias::from_number(ASKED.load(Ordering::Relaxed).into());
        tracing::info!(mode = mode.name(), "sampler: the title's upscaler LOD bias (texture_sharpness, LARP_SECONDARY_MIP_BIAS)");
        mode
    })
}

/// What [`ask_aniso16`] was given last. Off unless asked for (VODKA `951d032`
/// has it on by default; this tree keeps its own lower levels as the default).
static ASKED_ANISO16: AtomicBool = AtomicBool::new(false);

/// Chooses whether the title's anisotropic samplers filter at 16x or at its
/// own level. Given like [`ask_texture_sharpness`], but read once with the
/// device: the static samplers are part of the pipelines.
pub fn ask_aniso16(on: bool) {
    ASKED_ANISO16.store(on, Ordering::Relaxed);
}

/// Whether this run filters at 16x, logged once.
pub(crate) fn aniso16() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = ASKED_ANISO16.load(Ordering::Relaxed);
        tracing::info!(on, "sampler: 16x anisotropic filtering (anisotropic_filtering, LARP_ANISO_16)");
        on
    })
}

/// The anisotropy of a sampler with this `D3D12_FILTER`, `own` the title's: at
/// 16x every one that filters anisotropically already, however little. Others
/// stay as they are: point, linear, comparison, minimum and maximum ones. The
/// choice of samplers is larp-more-better's (VODKA `951d032`).
pub(crate) fn ratio(filter: u32, own: u32, aniso16: bool) -> u32 {
    if aniso16 && filter == D3D12_FILTER_ANISOTROPIC.0 as u32 { 16 } else { own }
}

/// What this run's samplers are made with, as [`ask_texture_sharpness`] and
/// [`ask_aniso16`] take it. Fixes both for the run, like a first sampler.
pub fn sampler_options() -> (u32, bool) {
    (upscaler_bias() as u32, aniso16())
}

/// Nyquist floor for negative console secondary LOD bias under an active
/// upscaler of linear scale `render / output` (`log2(scale).min(0.0)`).
fn nyquist_secondary_floor(upscaler_scale: Option<f32>) -> Option<f32> {
    let scale = upscaler_scale?;
    if !scale.is_finite() || scale <= 0.0 {
        return None;
    }
    Some(scale.log2().min(0.0))
}

fn active_upscaler_scale() -> Option<f32> {
    crate::dlss::dlss_scale()
}

/// Queries `device` directly for `D3D12_OPTIONS19::AnisoFilterWithPointMipSupported`.
/// Older runtimes may reject `D3D12_FEATURE_D3D12_OPTIONS19`, which means no.
fn query_aniso_point_mip(device: &ID3D12Device) -> bool {
    let mut options = D3D12_FEATURE_DATA_D3D12_OPTIONS19::default();
    // SAFETY: `device` is a live shared `ID3D12Device` COM reference upheld by
    // the caller, `options` is an initialized stack-local
    // `D3D12_FEATURE_DATA_D3D12_OPTIONS19` exclusively owned here, and the
    // `D3D12_FEATURE_D3D12_OPTIONS19` query matches its exact type and byte
    // size. Older runtimes may fail the query, which maps to unsupported.
    unsafe {
        device.CheckFeatureSupport(
            D3D12_FEATURE_D3D12_OPTIONS19,
            (&raw mut options).cast(),
            size_of_val(&options) as u32,
        )
    }
    .is_ok()
        && options.AnisoFilterWithPointMipSupported.as_bool()
}

/// Whether `device` filters anisotropically with point mips
/// (`D3D12_OPTIONS19`, optional): queried once for the host device. Older
/// runtimes do not know the query, which means no.
pub(crate) fn aniso_point_mip(device: &ID3D12Device) -> bool {
    static SUPPORTED: OnceLock<bool> = OnceLock::new();
    *SUPPORTED.get_or_init(|| query_aniso_point_mip(device))
}

/// Maps a console address mode (`1..=5`) to host D3D12, falling back to `CLAMP`.
fn address_mode(mode: u32) -> D3D12_TEXTURE_ADDRESS_MODE {
    match mode {
        1..=5 => D3D12_TEXTURE_ADDRESS_MODE(mode as i32),
        _ => D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
    }
}

/// Maps a console comparison function (`1..=8`) to host D3D12, falling back to `NEVER`.
fn comparison_func(func: u32) -> D3D12_COMPARISON_FUNC {
    match func {
        1..=8 => D3D12_COMPARISON_FUNC(func as i32),
        _ => D3D12_COMPARISON_FUNC_NEVER,
    }
}

/// Sanitizes an LOD bound for D3D12, substituting `fallback` for `NaN` and clamping infinities.
fn finite_lod(value: f32, fallback: f32) -> f32 {
    if value.is_nan() {
        fallback
    } else {
        value.clamp(-D3D12_FLOAT32_MAX, D3D12_FLOAT32_MAX)
    }
}

/// Sanitizes a border color component for D3D12, replacing `NaN` with `0.0` and clamping to `[0.0, 1.0]`.
fn border_component(value: f32) -> f32 {
    if value.is_nan() {
        0.0
    } else {
        value.clamp(
            D3D12_MIN_BORDER_COLOR_COMPONENT,
            D3D12_MAX_BORDER_COLOR_COMPONENT,
        )
    }
}

/// The console's sampler description (27 words): flags, magnification,
/// minification, mip and depth filters, filter mode, three address modes,
/// minimum and maximum LOD, LOD bias, secondary bias, anisotropy, its bias
/// and threshold, comparison, border color, then tuning words.
///
/// `aniso_point_mip`: as [`aniso_point_mip`] reports.
pub(crate) fn console(words: &[u32; 27], aniso_point_mip: bool) -> D3D12_SAMPLER_DESC {
    let f = |i: usize| f32::from_bits(words[i]);
    Fields {
        mag: words[1],
        min: words[2],
        mip: words[3],
        mode: words[5],
        address: [words[6], words[7], words[8]],
        min_lod: f(9),
        max_lod: f(10),
        bias: [f(11), f(12)],
        anisotropy: words[13],
        compare: words[16],
        border: [f(17), f(18), f(19), f(20)],
    }
    .host(aniso_point_mip)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Creates an isolated D3D12 device (default adapter, then WARP) without
    /// touching `crate::host` or `aniso_point_mip`'s `OnceLock`, returning
    /// `None` when no D3D12 device is available.
    fn bare_d3d12_device() -> Option<ID3D12Device> {
        use windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_12_0;
        use windows::Win32::Graphics::Dxgi::{
            CreateDXGIFactory2, DXGI_CREATE_FACTORY_FLAGS, IDXGIAdapter1, IDXGIFactory4,
        };

        let mut device: Option<ID3D12Device> = None;
        // SAFETY: `None` selects the default adapter and `&mut device` is a
        // valid stack out-pointer for the newly created COM interface.
        if unsafe { D3D12CreateDevice(None, D3D_FEATURE_LEVEL_12_0, &mut device) }.is_ok()
            && let Some(device) = device
        {
            return Some(device);
        }
        let mut warp: Option<ID3D12Device> = None;
        // SAFETY: valid DXGI flags and stack out-pointers; `adapter` stays
        // live through `D3D12CreateDevice`.
        unsafe {
            let factory: IDXGIFactory4 = CreateDXGIFactory2(DXGI_CREATE_FACTORY_FLAGS(0)).ok()?;
            let adapter: IDXGIAdapter1 = factory.EnumWarpAdapter().ok()?;
            D3D12CreateDevice(&adapter, D3D_FEATURE_LEVEL_12_0, &mut warp).ok()?;
        }
        warp
    }

    #[test]
    fn console_descriptions_decode() {
        let mut w = [0u32; 27];
        w[1] = 1; // bilinear magnification
        w[2] = 0; // point minification
        w[3] = 2; // linear mips
        w[6..9].copy_from_slice(&[3, 3, 3]);
        w[10] = 1000.0f32.to_bits();
        let d = console(&w, true);
        assert_eq!(d.Filter.0, 0x5, "min point, mag and mip linear");
        assert_eq!(d.AddressW, D3D12_TEXTURE_ADDRESS_MODE_CLAMP);
        assert_eq!(d.MaxLOD, 1000.0);
        // A less-or-equal test makes a comparison sampler; never and always do not.
        w[16] = 4;
        assert_eq!(console(&w, true).Filter.0, 0x85);
        assert_eq!(
            console(&w, true).ComparisonFunc,
            D3D12_COMPARISON_FUNC_LESS_EQUAL
        );
        w[16] = 1;
        assert_eq!(console(&w, true).Filter.0, 0x5);
        w[16] = 8;
        assert_eq!(console(&w, true).Filter.0, 0x5);
        assert_eq!(console(&w, true).ComparisonFunc, D3D12_COMPARISON_FUNC_NEVER);
    }

    #[test]
    fn anisotropy_is_clamped_to_d3d12_limits() {
        let mut w = [0u32; 27];
        w[1] = 2; // anisotropic magnification
        for (requested, expected) in [(0, 1), (1, 1), (16, 16), (17, 16)] {
            w[13] = requested;
            assert_eq!(console(&w, true).MaxAnisotropy, expected);
        }

        w[1] = 1; // non-anisotropic filters always use the D3D12 minimum
        w[13] = 17;
        assert_eq!(console(&w, true).MaxAnisotropy, 1);
    }

    #[test]
    fn anisotropic_samplers_keep_point_mips_where_the_host_can() {
        let mut w = [0u32; 27];
        w[1] = 3; // anisotropic bilinear magnification
        w[2] = 3; // and minification
        w[13] = 8;
        for (mip, supported, filter) in [
            (1, true, 0x54),
            (1, false, 0x55),
            (2, true, 0x55),
            (2, false, 0x55),
            (0, true, 0x54),
            (0, false, 0x55),
        ] {
            w[3] = mip;
            let d = console(&w, supported);
            assert_eq!(
                d.Filter.0, filter,
                "mip filter {mip}, point-mip support {supported}"
            );
            assert_eq!(d.MaxAnisotropy, 8);
        }
        w[3] = 1;
        w[16] = 4; // less or equal: a comparison sampler
        assert_eq!(console(&w, true).Filter.0, 0xd4);
        assert_eq!(console(&w, false).Filter.0, 0xd5);
        w[16] = 0;
        w[5] = 2; // maximum reduction
        assert_eq!(console(&w, true).Filter.0, 0x1d4);
        assert_eq!(console(&w, false).Filter.0, 0x1d5);
        w[5] = 1; // minimum reduction
        assert_eq!(console(&w, true).Filter.0, 0x154);
        assert_eq!(console(&w, false).Filter.0, 0x155);
    }

    #[test]
    fn the_host_takes_its_anisotropic_samplers() {
        let Some(device) = bare_d3d12_device() else {
            eprintln!("skipped: no D3D12 device available");
            return;
        };
        let supported = query_aniso_point_mip(&device);
        let mut w = [0u32; 27];
        (w[1], w[2], w[3], w[13]) = (3, 3, 1, 16);
        let point_mip = console(&w, supported);
        assert_eq!(point_mip.Filter.0, if supported { 0x54 } else { 0x55 });

        w[3] = 2;
        let linear_mip = console(&w, supported);
        assert_eq!(linear_mip.Filter.0, 0x55);

        let mut bad = [0u32; 27];
        bad[6..9].copy_from_slice(&[0, 6, 99]);
        bad[9] = f32::NAN.to_bits();
        bad[10] = f32::INFINITY.to_bits();
        bad[11] = f32::NAN.to_bits();
        bad[16] = u32::MAX;
        let sanitized = console(&bad, supported);

        let heap_desc = D3D12_DESCRIPTOR_HEAP_DESC {
            Type: D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER,
            NumDescriptors: 1,
            Flags: D3D12_DESCRIPTOR_HEAP_FLAG_NONE,
            NodeMask: 0,
        };
        // SAFETY: `device` is a live `ID3D12Device` created above, and `heap`
        // owns a 1-slot sampler heap whose start handle is valid for
        // `CreateSampler`.
        unsafe {
            let heap: ID3D12DescriptorHeap = device
                .CreateDescriptorHeap(&heap_desc)
                .expect("create sampler descriptor heap");
            let slot = heap.GetCPUDescriptorHandleForHeapStart();
            device.CreateSampler(&point_mip, slot);
            device.CreateSampler(&linear_mip, slot);
            device.CreateSampler(&sanitized, slot);
            let reason = device.GetDeviceRemovedReason();
            assert!(
                reason.is_ok(),
                "point-mip support {supported}: {reason:?}"
            );
        }
    }

    #[test]
    fn mip_none_clamps_to_min_lod_and_inverted_lod_range_clamps() {
        let mut w = [0u32; 27];
        w[3] = 0; // mip none
        w[9] = 3.0f32.to_bits();
        w[10] = 8.0f32.to_bits();
        let d = console(&w, true);
        assert_eq!((d.MinLOD, d.MaxLOD), (3.0, 3.0));

        w[9] = f32::NAN.to_bits();
        w[10] = 8.0f32.to_bits();
        let d = console(&w, true);
        assert_eq!((d.MinLOD, d.MaxLOD), (0.0, 0.0));

        w[9] = f32::INFINITY.to_bits();
        w[10] = 8.0f32.to_bits();
        let d = console(&w, true);
        assert_eq!((d.MinLOD, d.MaxLOD), (D3D12_FLOAT32_MAX, D3D12_FLOAT32_MAX));

        w[3] = 2; // linear mips
        w[9] = 4.0f32.to_bits();
        w[10] = 1.0f32.to_bits();
        let d = console(&w, true);
        assert_eq!((d.MinLOD, d.MaxLOD), (4.0, 4.0));

        w[9] = f32::NAN.to_bits();
        w[10] = f32::INFINITY.to_bits();
        let d = console(&w, true);
        assert_eq!((d.MinLOD, d.MaxLOD), (0.0, D3D12_FLOAT32_MAX));

        w[9] = 2.5f32.to_bits();
        w[10] = f32::NAN.to_bits();
        let d = console(&w, true);
        assert_eq!((d.MinLOD, d.MaxLOD), (2.5, 2.5));

        w[9] = f32::NEG_INFINITY.to_bits();
        w[10] = f32::NEG_INFINITY.to_bits();
        let d = console(&w, true);
        assert_eq!(
            (d.MinLOD, d.MaxLOD),
            (-D3D12_FLOAT32_MAX, -D3D12_FLOAT32_MAX)
        );
    }

    #[test]
    fn bias_address_and_comparison_stay_in_host_bounds() {
        let mut w = [0u32; 27];
        w[6..9].copy_from_slice(&[0, 6, 3]);
        w[11] = 24.0f32.to_bits();
        w[16] = 99;
        let d = console(&w, true);
        assert_eq!(d.MipLODBias, D3D12_MIP_LOD_BIAS_MAX);
        assert_eq!(
            [d.AddressU, d.AddressV, d.AddressW],
            [D3D12_TEXTURE_ADDRESS_MODE_CLAMP; 3]
        );
        assert_eq!(d.ComparisonFunc, D3D12_COMPARISON_FUNC_NEVER);

        w[11] = (-24.0f32).to_bits();
        w[5] = 1; // minimum reduction
        w[16] = 4; // less-or-equal, ignored when reduction != 1
        let d = console(&w, true);
        assert_eq!(d.MipLODBias, D3D12_MIP_LOD_BIAS_MIN);
        assert_eq!(d.ComparisonFunc, D3D12_COMPARISON_FUNC_NEVER);

        w[11] = f32::NAN.to_bits();
        w[5] = 0; // plain mode, reduction == 1 from compare == 4
        w[6..9].copy_from_slice(&[1, 4, 5]);
        w[16] = 4;
        let d = console(&w, true);
        assert_eq!(d.MipLODBias, 0.0);
        assert_eq!(
            [d.AddressU, d.AddressV, d.AddressW],
            [
                D3D12_TEXTURE_ADDRESS_MODE_WRAP,
                D3D12_TEXTURE_ADDRESS_MODE_BORDER,
                D3D12_TEXTURE_ADDRESS_MODE_MIRROR_ONCE,
            ]
        );
        assert_eq!(d.ComparisonFunc, D3D12_COMPARISON_FUNC_LESS_EQUAL);
    }

    /// The host bias for a description whose LOD bias word is `primary` and
    /// secondary bias word is `secondary`, every other word left at zero.
    fn summed_bias(primary: f32, secondary: f32) -> f32 {
        let mut w = [0u32; 27];
        w[11] = primary.to_bits();
        w[12] = secondary.to_bits();
        console(&w, true).MipLODBias
    }

    #[test]
    fn both_lod_bias_words_add_into_the_host_bias() {
        // An upscaler at half the output size per axis asks for
        // log2(1/2) - 1 = -2 in the secondary word alone.
        assert_eq!(summed_bias(0.0, -2.0), -2.0);
        // The primary word alone keeps its meaning.
        assert_eq!(summed_bias(0.75, 0.0), 0.75);
        // Both words set: 0.5 + -1.5.
        assert_eq!(summed_bias(0.5, -1.5), -1.0);
        // A sum past the host range clamps to its D3D12 limits (-16, 15.99),
        // even when each word alone is inside it.
        assert_eq!(summed_bias(-10.0, -10.0), D3D12_MIP_LOD_BIAS_MIN);
        assert_eq!(summed_bias(10.0, 10.0), D3D12_MIP_LOD_BIAS_MAX);
        assert_eq!(summed_bias(f32::INFINITY, 1.0), D3D12_MIP_LOD_BIAS_MAX);
        assert_eq!(summed_bias(-1.0, f32::NEG_INFINITY), D3D12_MIP_LOD_BIAS_MIN);
        assert_eq!(summed_bias(f32::MAX, f32::MAX), D3D12_MIP_LOD_BIAS_MAX);
    }

    #[test]
    fn a_nan_lod_bias_word_drops_out_of_the_sum() {
        // A NaN word counts as no bias; the other word still applies.
        assert_eq!(summed_bias(f32::NAN, -1.5), -1.5);
        assert_eq!(summed_bias(0.25, f32::NAN), 0.25);
        assert_eq!(summed_bias(f32::NAN, f32::NAN), 0.0);
        // Opposite infinities have no sum (NaN): no bias.
        assert_eq!(summed_bias(f32::INFINITY, f32::NEG_INFINITY), 0.0);
        assert_eq!(summed_bias(f32::NEG_INFINITY, f32::INFINITY), 0.0);
    }

    /// An immediate sampler's two bias fields reach the host as the same one
    /// bias as a heap sampler given those values. This checks the immediate
    /// decode of both fields, and that the heap path still takes its bias
    /// from the function the decode uses; the sum and clamp themselves are
    /// checked with plain values elsewhere. Word 2's bias fields are signed
    /// fixed point (primary bits 0-13 with 8 fraction bits, secondary bits
    /// 14-19 with 4).
    #[test]
    fn immediate_and_heap_samplers_bias_alike() {
        for (primary, secondary, raw_primary, raw_secondary) in [
            (0.0f32, -2.0f32, 0u32, 0x20u32),
            (0.75, -1.0, 0xc0, 0x30),
            (-1.5, 0.5, 0x3e80, 0x08),
            (15.5, 1.9375, 0xf80, 0x1f),
            (-16.0, -2.0, 0x3000, 0x20),
            (31.99609375, 0.0, 0x1fff, 0),
        ] {
            let immediate = larp_shader::emit::StaticSampler::from_words([
                0,
                0,
                raw_primary | raw_secondary << 14,
                0,
            ]);
            assert_eq!(
                immediate.mip_lod_bias,
                summed_bias(primary, secondary),
                "primary {primary}, secondary {secondary}"
            );
        }
    }

    /// The shared clamp's limits are D3D12's.
    #[test]
    fn the_shared_bias_limits_are_d3d12s() {
        assert_eq!(larp_shader::emit::MIP_LOD_BIAS_MIN, D3D12_MIP_LOD_BIAS_MIN);
        assert_eq!(larp_shader::emit::MIP_LOD_BIAS_MAX, D3D12_MIP_LOD_BIAS_MAX);
    }

    #[test]
    fn comparison_func_rejects_out_of_range_values() {
        assert_eq!(comparison_func(0), D3D12_COMPARISON_FUNC_NEVER);
        for valid in 1..=8 {
            assert_eq!(comparison_func(valid), D3D12_COMPARISON_FUNC(valid as i32));
        }
        assert_eq!(comparison_func(9), D3D12_COMPARISON_FUNC_NEVER);
        assert_eq!(comparison_func(u32::MAX), D3D12_COMPARISON_FUNC_NEVER);

        let mut w = [0u32; 27];
        for valid_compare in 2..=7 {
            w[16] = valid_compare;
            let d = console(&w, true);
            assert_eq!(
                d.ComparisonFunc,
                D3D12_COMPARISON_FUNC(valid_compare as i32)
            );
            assert_eq!(
                (d.Filter.0 >> 7) & 3,
                1,
                "compare={valid_compare} must select comparison reduction"
            );
        }
        for invalid in [0u32, 1, 8, 9, 10, u32::MAX] {
            w[16] = invalid;
            let d = console(&w, true);
            assert_eq!(d.ComparisonFunc, D3D12_COMPARISON_FUNC_NEVER);
            assert_eq!(
                (d.Filter.0 >> 7) & 3,
                0,
                "compare={invalid} must not set comparison reduction"
            );
        }
    }

    #[test]
    fn border_color_components_sanitize_nan_inf_and_out_of_range() {
        let mut w = [0u32; 27];
        w[6..9].copy_from_slice(&[4, 4, 4]); // BORDER
        for (i, value) in [f32::NAN, f32::NEG_INFINITY, f32::INFINITY, 2.5]
            .into_iter()
            .enumerate()
        {
            w[17 + i] = value.to_bits();
        }
        let d = console(&w, true);
        assert_eq!(
            [d.AddressU, d.AddressV, d.AddressW],
            [D3D12_TEXTURE_ADDRESS_MODE_BORDER; 3]
        );
        assert_eq!(d.BorderColor, [0.0, 0.0, 1.0, 1.0]);

        for (i, value) in [-0.25f32, 0.0, 0.5, 1.0].into_iter().enumerate() {
            w[17 + i] = value.to_bits();
        }
        let d = console(&w, true);
        assert_eq!(d.BorderColor, [0.0, 0.0, 0.5, 1.0]);
    }

    #[test]
    fn max_anisotropy_clamps_boundary_values() {
        let mut w = [0u32; 27];
        w[1] = 3; // anisotropic bilinear magnification
        w[2] = 3; // and minification
        for (raw, expected) in [(0, 1), (1, 1), (16, 16), (17, 16)] {
            w[13] = raw;
            assert_eq!(
                console(&w, true).MaxAnisotropy,
                expected,
                "anisotropic raw anisotropy {raw}"
            );
        }

        // Non-anisotropic samplers ignore console anisotropy and clamp to 1.
        w[1] = 1; // bilinear
        w[2] = 1;
        w[13] = 16;
        assert_eq!(console(&w, true).MaxAnisotropy, 1);
    }

    #[test]
    fn upscaler_nyquist_floor_attenuates_filtered_mipped_secondary_bias_only() {
        let filtered = |primary: f32, secondary: f32| Fields {
            mag: 3,
            min: 3,
            mip: 2,
            mode: 0,
            address: [1, 1, 1],
            anisotropy: 8,
            compare: 0,
            min_lod: 0.0,
            max_lod: 12.0,
            bias: [primary, secondary],
            border: [0.0; 4],
        };

        // Without an active upscaler, console secondary bias passes through verbatim.
        assert_eq!(filtered(0.0, -1.585).host_with_upscale(true, None).MipLODBias, -1.585);

        // DLAA (1.0x): secondary -1.0 is lifted to 0.0, preserving primary bias.
        assert_eq!(filtered(0.0, -1.0).host_with_upscale(true, Some(1.0)).MipLODBias, 0.0);
        assert_eq!(filtered(-0.25, -1.0).host_with_upscale(true, Some(1.0)).MipLODBias, -0.25);

        // Quality (2/3x): log2(2/3) ~= -0.5849625 lifts -1.585 while milder -0.25 stays intact.
        let quality = 2.0f32 / 3.0;
        let q_bias = filtered(0.0, -1.585).host_with_upscale(true, Some(quality)).MipLODBias;
        assert!((q_bias - quality.log2()).abs() < 1e-5, "got {q_bias}");
        assert_eq!(filtered(0.0, -0.25).host_with_upscale(true, Some(quality)).MipLODBias, -0.25);

        // Performance (0.5x) and Ultra Performance (1/3x): floor follows true log2(scale)
        // (-1.0 at 0.5x, -1.585 at 1/3x) so below-half modes stay at Nyquist sharpness.
        assert_eq!(filtered(0.0, -2.0).host_with_upscale(true, Some(0.5)).MipLODBias, -1.0);
        let ultra_perf = 1.0f32 / 3.0;
        let up_bias = filtered(0.0, -2.585).host_with_upscale(true, Some(ultra_perf)).MipLODBias;
        assert!((up_bias - ultra_perf.log2()).abs() < 1e-5, "got {up_bias}");

        // Positive secondary bias is never modified.
        assert_eq!(filtered(0.0, 0.75).host_with_upscale(true, Some(1.0)).MipLODBias, 0.75);

        // Comparison, reduction, point-only, mip-none, and flat-LOD samplers stay untouched.
        let mut cmp = filtered(0.0, -1.5);
        cmp.compare = 4; // LESS_EQUAL
        assert_eq!(cmp.host_with_upscale(true, Some(1.0)).MipLODBias, -1.5);

        let mut red = filtered(0.0, -1.5);
        red.mode = 2; // MAX reduction
        assert_eq!(red.host_with_upscale(true, Some(1.0)).MipLODBias, -1.5);

        let mut point = filtered(0.0, -1.5);
        (point.mag, point.min) = (0, 0);
        assert_eq!(point.host_with_upscale(true, Some(1.0)).MipLODBias, -1.5);

        let mut no_mip = filtered(0.0, -1.5);
        no_mip.mip = 0;
        assert_eq!(no_mip.host_with_upscale(true, Some(1.0)).MipLODBias, -1.5);

        let mut flat_lod = filtered(0.0, -1.5);
        flat_lod.max_lod = 0.0;
        assert_eq!(flat_lod.host_with_upscale(true, Some(1.0)).MipLODBias, -1.5);

        // Invalid scales or NaN/Inf secondary bias degrade safely.
        assert_eq!(filtered(0.0, -1.5).host_with_upscale(true, Some(0.0)).MipLODBias, -1.5);
        assert_eq!(filtered(0.0, -1.5).host_with_upscale(true, Some(f32::NAN)).MipLODBias, -1.5);
        assert_eq!(filtered(0.5, f32::NAN).host_with_upscale(true, Some(1.0)).MipLODBias, 0.5);
    }

    const MODES: [UpscalerBias; 3] = [UpscalerBias::Sharp, UpscalerBias::Soft, UpscalerBias::Off];

    /// Console sampler fields with the shape the option tests ask for.
    fn shaped(mag: u32, min: u32, anisotropy: u32, change: impl FnOnce(&mut Fields)) -> Fields {
        let mut fields = Fields {
            mag,
            min,
            mip: 2,
            mode: 0,
            address: [1, 1, 1],
            anisotropy,
            compare: 0,
            min_lod: 0.0,
            max_lod: 12.0,
            bias: [0.0; 2],
            border: [0.0; 4],
        };
        change(&mut fields);
        fields
    }

    /// Textures stay sharp by default: the mode this tree has always given is
    /// the default and the one the menu names (`texture_sharpness`).
    #[test]
    fn textures_are_sharp_unless_asked() {
        assert_eq!(DEFAULT_UPSCALER_BIAS, UpscalerBias::Sharp);
        assert_eq!(UpscalerBias::from_number(u32::MAX), UpscalerBias::Sharp);
    }

    /// `LARP_SECONDARY_MIP_BIAS` takes the mode names and the words the
    /// switch took when it was only on or off.
    #[test]
    fn the_switch_takes_its_modes_and_the_old_words() {
        for (words, mode) in [
            (&["sharp", "1", "on", "true", "yes", " Sharp ", "1 ", "Yes\r\n"][..], Some(UpscalerBias::Sharp)),
            (&["soft", "SOFT", " soft\t"][..], Some(UpscalerBias::Soft)),
            (&["off", "0", "false", "no", "OFF", " 0 "][..], Some(UpscalerBias::Off)),
            (&["", "  ", "2", "-0.5", "auto", "softer"][..], None),
        ] {
            for word in words {
                assert_eq!(UpscalerBias::parse(word), mode, "{word:?}");
            }
        }
        for mode in MODES {
            assert_eq!(UpscalerBias::parse(mode.name()), Some(mode));
            assert_eq!(UpscalerBias::from_number(mode as u32), mode);
            assert_eq!(parse_texture_sharpness(mode.name()), Some(mode as u32));
        }
    }

    /// Sharp is word 12 as the title gives it, soft one level up and never
    /// above 0, off none of it; a positive word 12 is a sampler's own blur,
    /// kept whole unless off, and the primary bias stays either way.
    #[test]
    fn each_mode_bends_word_12_as_the_option_says() {
        let bias = |primary: f32, secondary: f32, mode: UpscalerBias| {
            shaped(3, 3, 8, |f| f.bias = [primary, secondary])
                .host_with(true, None, mode, false)
                .MipLODBias
        };
        for (secondary, sharp, soft, off) in [
            (-1.5f32, -1.5f32, -0.5f32, 0.0f32),
            (-1.0, -1.0, 0.0, 0.0),
            (-2.0, -2.0, -1.0, 0.0),
            (-0.0, -0.0, -0.0, -0.0),
            (0.0, 0.0, 0.0, 0.0),
            (0.75, 0.75, 0.75, 0.0),
        ] {
            for (mode, expected) in MODES.into_iter().zip([sharp, soft, off]) {
                let got = bias(0.0, secondary, mode);
                assert!((got - expected).abs() < 1e-6, "{mode:?} {secondary}: {got} != {expected}");
            }
        }
        // The primary bias stays with every mode.
        assert_eq!(bias(0.5, -1.5, UpscalerBias::Sharp), -1.0);
        assert_eq!(bias(0.5, -1.5, UpscalerBias::Soft), 0.0);
        assert_eq!(bias(0.5, -1.5, UpscalerBias::Off), 0.5);
        // A non-finite word 12 is no bias: soft and off drop it, sharp passes
        // it on to the shared clamp as before.
        for (value, soft, off) in [
            (f32::NAN, 0.0f32, 0.0f32),
            (f32::INFINITY, 0.0, 0.0),
            (f32::NEG_INFINITY, 0.0, 0.0),
        ] {
            for (mode, expected) in [(UpscalerBias::Soft, soft), (UpscalerBias::Off, off)] {
                let got = bias(0.0, value, mode);
                assert_eq!(got, expected, "{mode:?} {value}");
            }
        }
    }

    /// At each upscaler mode: without one of ours, word 12 as the title wrote
    /// it; with one, the Nyquist floor this tree has always applied holds
    /// sharp and soft at `log2(render / output)`.
    #[test]
    fn the_modes_follow_the_render_scale_and_the_titles_own_bias() {
        let bias = |mode: UpscalerBias, scale: Option<f32>, word12: f32| {
            shaped(3, 3, 8, |f| f.bias = [0.0, word12])
                .host_with(true, scale, mode, false)
                .MipLODBias
        };
        // The title's own upscaler (DLAA, quality, balanced, performance, ultra
        // performance), as the title writes word 12 there.
        for (word12, sharp, soft) in [
            (-1.0f32, -1.0f32, 0.0f32),
            (-1.585, -1.585, -0.585),
            (-1.786, -1.786, -0.786),
            (-2.0, -2.0, -1.0),
            (-2.585, -2.585, -1.585),
        ] {
            assert!((bias(UpscalerBias::Sharp, None, word12) - sharp).abs() < 1e-6, "{word12}");
            assert!((bias(UpscalerBias::Soft, None, word12) - soft).abs() < 1e-6, "{word12}");
            assert_eq!(bias(UpscalerBias::Off, None, word12), 0.0);
        }
        // With ours at a scale.
        for (scale, word12) in [(1.0f32, -1.0f32), (2.0 / 3.0, -1.585), (0.58, -1.786), (0.5, -2.0), (1.0 / 3.0, -2.585)] {
            let want = scale.log2();
            for mode in [UpscalerBias::Sharp, UpscalerBias::Soft] {
                let got = bias(mode, Some(scale), word12);
                assert!((got - want).abs() < 1e-3, "{mode:?} at {scale}: {got} != {want}");
            }
            assert_eq!(bias(UpscalerBias::Off, Some(scale), word12), 0.0);
        }
    }

    /// With the option off, the anisotropic filtering is the title's own
    /// levels; with it on, every sampler that filters anisotropically goes to
    /// 16x and nothing else moves. Raised, an anisotropic point sampler with
    /// one tap stays a point sampler.
    #[test]
    fn aniso16_raises_what_the_title_filters_anisotropically_and_nothing_else() {
        let ratios = |fields: Fields| {
            [false, true].map(|on| fields.host_with(true, None, UpscalerBias::Sharp, on).MaxAnisotropy)
        };
        for (mag, min) in [(3, 3), (1, 3), (3, 1), (2, 3), (2, 1)] {
            for own in [1, 2, 4, 8, 16] {
                assert_eq!(ratios(shaped(mag, min, own, |_| ())), [own, 16], "{mag} {min} {own}");
            }
        }
        // The linear mips the host takes make the filter 0x55 (`D3D12_FILTER_ANISOTROPIC`);
        // point mips where the host has them (0x54) are not raised.
        assert_eq!(shaped(3, 3, 4, |f| f.mip = 2).host_with(true, None, UpscalerBias::Sharp, true).Filter.0, 0x55);
        assert_eq!(ratios(shaped(3, 3, 4, |f| f.mip = 1)), [4, 4]);
        for (what, fields) in [
            ("trilinear", shaped(1, 1, 4, |_| ())),
            ("point", shaped(0, 0, 4, |_| ())),
        ] {
            assert_eq!(ratios(fields), [1, 1], "{what}");
        }
        for (what, fields) in [
            ("comparison", shaped(3, 3, 4, |f| f.compare = 4)),
            ("minimum", shaped(3, 3, 4, |f| f.mode = 1)),
            ("maximum", shaped(3, 3, 4, |f| f.mode = 2)),
        ] {
            assert_eq!(ratios(fields), [4, 4], "{what}");
        }
    }

    #[test]
    fn an_anisotropic_point_sampler_with_one_tap_is_a_point_sampler_with_aniso16() {
        for own in [0, 1] {
            for (mip, filter) in [
                (1, D3D12_FILTER_MIN_MAG_MIP_POINT),
                (2, D3D12_FILTER_MIN_MAG_POINT_MIP_LINEAR),
            ] {
                let fields = shaped(2, 2, own, |f| f.mip = mip);
                // Raised to 16x it must stay a point sampler.
                let on = fields.host_with(true, None, UpscalerBias::Sharp, true);
                assert_eq!((on.Filter, on.MaxAnisotropy), (filter, 1));
                assert_eq!(ratio(on.Filter.0 as u32, on.MaxAnisotropy, true), 1);
                // Without the option the title's own translation is kept: the
                // anisotropic filter with one tap (`0x54`, with linear mips 1).
                let off = fields.host_with(true, None, UpscalerBias::Sharp, false);
                assert_eq!((off.Filter.0, off.MaxAnisotropy), (0x54 | i32::from(mip == 2), 1));
            }
        }
        // Without a mip filter it reads its first mip, as every sampler does.
        let flat = shaped(2, 2, 1, |f| (f.mip, f.min_lod, f.max_lod) = (0, 2.0, 9.0));
        let d = flat.host_with(true, None, UpscalerBias::Sharp, true);
        assert_eq!((d.Filter, d.MinLOD, d.MaxLOD), (D3D12_FILTER_MIN_MAG_MIP_POINT, 2.0, 2.0));
        // The rest of it stays, its bias too.
        let own = shaped(2, 2, 1, |f| (f.min_lod, f.max_lod, f.bias[0]) = (1.0, 9.0, -0.5));
        let d = own.host_with(true, None, UpscalerBias::Sharp, true);
        assert_eq!((d.MinLOD, d.MaxLOD, d.MipLODBias), (1.0, 9.0, -0.5));
        // Two taps are anisotropic as they were.
        let more = shaped(2, 2, 2, |_| ()).host_with(true, None, UpscalerBias::Sharp, true);
        assert_eq!((more.Filter.0, more.MaxAnisotropy), (0x55, 16));
    }
}
