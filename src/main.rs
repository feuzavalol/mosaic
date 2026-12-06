use clap::{Parser, ValueEnum};
use image::{DynamicImage, ImageBuffer, Rgba};
use mosaic::{get_preset, perform_mosaic, Config, Image, Preset, Resolution};
use std::path::PathBuf;

#[derive(Clone, Copy, ValueEnum)]
enum ModeArg {
    Random,
    RandomGrid,
    Pixel,
}

#[derive(Clone, Copy, ValueEnum)]
enum ResolutionArg {
    UltraLow,
    Low,
    MediumLow,
    MediumHigh,
    High,
    UltraHigh,
}

impl From<ModeArg> for Config {
    fn from(m: ModeArg) -> Self {
        match m {
            ModeArg::Random => Config::Random,
            ModeArg::RandomGrid => Config::RandomGrid,
            ModeArg::Pixel => Config::Pixel,
        }
    }
}

impl From<ResolutionArg> for Resolution {
    fn from(r: ResolutionArg) -> Self {
        match r {
            ResolutionArg::UltraLow => Resolution::UltraLow,
            ResolutionArg::Low => Resolution::Low,
            ResolutionArg::MediumLow => Resolution::MediumLow,
            ResolutionArg::MediumHigh => Resolution::MediumHigh,
            ResolutionArg::High => Resolution::High,
            ResolutionArg::UltraHigh => Resolution::UltraHigh,
        }
    }
}

/// Apply a Voronoi-style mosaic effect to an image.
#[derive(Parser)]
struct Cli {
    /// Input image (png, jpg, ...)
    input: PathBuf,
    /// Output image (format deduced from the extension)
    output: PathBuf,

    /// How the cell centers are placed
    #[arg(short, long, value_enum, default_value_t = ModeArg::RandomGrid)]
    mode: ModeArg,

    /// Exact number of cells (overrides --resolution)
    #[arg(short, long, conflicts_with = "resolution")]
    nodes: Option<usize>,

    /// Named cell count for the chosen mode [default: medium-high]
    #[arg(short, long, value_enum)]
    resolution: Option<ResolutionArg>,

    /// Blend colors along the borders between cells
    #[arg(short, long)]
    edges: bool,
}

fn build_preset(cli: &Cli) -> Result<Preset, String> {
    let config: Config = cli.mode.into();
    let preset = match cli.nodes {
        Some(0) => return Err("--nodes must be at least 1".into()),
        Some(n) => Preset::new(None, n, config, cli.edges),
        None => {
            let res = cli.resolution.unwrap_or(ResolutionArg::MediumHigh).into();
            get_preset(config, res, cli.edges)
        }
    };
    if preset.has_edges && preset.nb_pixels < 2 {
        return Err("--edges needs at least 2 nodes".into());
    }
    Ok(preset)
}

fn run(cli: Cli) -> Result<(), String> {
    let preset = build_preset(&cli)?;

    let rgba = image::open(&cli.input).map_err(|e| e.to_string())?.to_rgba8();
    let (w, h) = rgba.dimensions();
    let mut img = Image {
        width: w as i32,
        height: h as i32,
        data: rgba.pixels().map(|p| u32::from_be_bytes([p[3], p[0], p[1], p[2]])).collect(), // ARGB
    };

    perform_mosaic(&mut img, &preset);

    let out: ImageBuffer<Rgba<u8>, Vec<u8>> = ImageBuffer::from_fn(w, h, |x, y| {
        let [a, r, g, b] = img.get_argb(x as i32, y as i32).to_be_bytes();
        Rgba([r, g, b, a])
    });
    let is_jpeg = cli
        .output
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| matches!(e.to_ascii_lowercase().as_str(), "jpg" | "jpeg"))
        .unwrap_or(false);
    if is_jpeg {
        DynamicImage::ImageRgba8(out).to_rgb8().save(&cli.output)
    } else {
        out.save(&cli.output)
    }
    .map_err(|e| e.to_string())
}

fn main() -> Result<(), String> {
    let cli = Cli::parse();
    // The Kd-tree is built by plain insertion and can get deep (esp. in `pixel` mode), so use a big stack.
    std::thread::Builder::new()
        .stack_size(256 * 1024 * 1024)
        .spawn(move || run(cli))
        .map_err(|e| e.to_string())?
        .join()
        .map_err(|_| "mosaic computation panicked".to_string())?
}