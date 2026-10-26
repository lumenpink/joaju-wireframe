use clap::Parser;
use std::fs;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "joaju-wireframe")]
#[command(about = "Declarative UI wireframes and mockups engine for Typst and SVG", long_about = None)]
struct Cli {
    /// Input file containing wireframe definition
    #[arg(value_name = "FILE")]
    input: Option<PathBuf>,

    /// Output format: typst or svg
    #[arg(short, long, default_value = "typst")]
    format: String,

    /// Output destination file
    #[arg(short, long)]
    output: Option<PathBuf>,
}

fn main() {
    let cli = Cli::parse();
    let content = match cli.input {
        Some(path) => fs::read_to_string(path).expect("Failed to read input file"),
        None => {
            use std::io::Read;
            let mut buf = String::new();
            std::io::stdin()
                .read_to_string(&mut buf)
                .expect("Failed to read stdin");
            buf
        }
    };

    let result = if cli.format == "svg" {
        joaju_wireframe::render_wireframe_svg(&content).expect("Failed to render SVG")
    } else {
        joaju_wireframe::render_wireframe_typst(&content).expect("Failed to render Typst")
    };

    match cli.output {
        Some(out) => fs::write(out, result).expect("Failed to write output"),
        None => println!("{}", result),
    }
}
