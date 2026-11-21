use crate::cli_args::CliArgs;
use crate::input_config::{InputImageReference, JsonConfigFile};
use clap::Parser;
use indicatif::{ParallelProgressIterator, ProgressBar, ProgressStyle};
use resvg::tiny_skia::Pixmap;
use resvg::usvg::{Options, Transform, Tree};
use std::fs;
use std::fs::File;
use std::io::BufReader;
use std::path::PathBuf;
use image::imageops::FilterType;
use image::RgbaImage;
use rayon::iter::{IndexedParallelIterator, IntoParallelRefIterator, ParallelIterator};

mod cli_args;
mod input_config;

fn main() {
    let args = CliArgs::parse();
    if let Err(e) = &args.validate() {
        eprintln!("Invalid Arguments: {}", e);
        return;
    }

    let config = match read_input_config(args.json_config_file) {
        Ok(config) => config,
        Err(e) => {
            eprintln!("Failed to read input config file: {}", e);
            return;
        }
    };

    let file_loading_progress_bar = ProgressBar::new(config.images.len() as u64);
    file_loading_progress_bar.set_style(
        ProgressStyle::with_template("[{elapsed_precise}] {spinner:.green} Transforming Files [{bar:40.cyan/blue}] {pos}/{len} ({percent}%) | ETA: {eta}")
            .unwrap()
            .progress_chars("#>-"),
    );

    let results = config.images.par_iter()
        .enumerate()
        .progress_with(file_loading_progress_bar)
        .map(|(_, x)| process_svg(x, &args.output_path))
        .collect::<Vec<_>>();
    println!("Processed {} SVG files", results.len());
}

fn read_input_config(path: PathBuf) -> Result<JsonConfigFile, Box<dyn std::error::Error>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let config = serde_json::from_reader(reader)?;
    Ok(config)
}

fn process_svg(
    image_reference: &InputImageReference,
    output_path: &PathBuf
) -> Result<(), String> {
    image_reference.validate_source_path()?;

    let file_content = fs::read(&image_reference.source_path)
        .map_err(|e| format!("Failed to read input image: {}", e))?;
    let svg = Tree::from_data(&file_content, &Options::default())
        .map_err(|e| format!("Failed to parse input image: {}", e))?;

    let png_pixmap = render_svg_to_png(&svg)?;
    let rgba_data = png_pixmap.pixels()
        .iter()
        .flat_map(|p| {
            let c = p.demultiply();
            [c.red(), c.green(), c.blue(), c.alpha()]
        })
        .collect::<Vec<_>>();
    let native_image = RgbaImage::from_raw(png_pixmap.width(), png_pixmap.height(), rgba_data)
        .ok_or("Failed to create RGBA Image from Pixmap Buffer")?;

    let scale_x = image_reference.target_width as f32 / png_pixmap.width() as f32;
    let scale_y = image_reference.target_height as f32 / png_pixmap.height() as f32;

    let (final_width, final_height) = match image_reference.respect_aspect_ratio {
        Some(true) => {
            let scale = scale_x.min(scale_y);
            let width = (png_pixmap.width() as f32 * scale).round() as u32;
            let height = (png_pixmap.height() as f32 * scale).round() as u32;
            (width, height)
        }
        _ => (image_reference.target_width, image_reference.target_height),
    };

    let resized_image = image::imageops::resize(
        &native_image,
        final_width,
        final_height,
        FilterType::Gaussian,
    );

    let file_stem = image_reference.source_path.file_stem()
        .unwrap_or_default()
        .to_string_lossy();
    let out_path = output_path.join(format!("{}.png", file_stem));

    resized_image.save(&out_path)
        .map_err(|e| format!("Failed to save PNG: {}", e))
}

fn render_svg_to_png(svg_tree: &Tree) -> Result<Pixmap, String> {
    let svg_size = svg_tree.size();
    let (width, height) = (svg_size.width() as u32, svg_size.height() as u32);

    let mut pixmap = Pixmap::new(width, height)
        .ok_or(format!("Failed to create Pixmap of size {}x{}", width, height))?;

    resvg::render(svg_tree, Transform::identity(), &mut pixmap.as_mut());
    Ok(pixmap)
}
