use clap::{Args, Parser, builder, crate_authors, crate_description, crate_name, crate_version};
use segul_core::core::sequence::transpose::SequenceTranspose;
use segul_core::helper::finder::SeqFileFinder;
use segul_core::helper::types::{DataType, InputFmt, OutputFmt};
use std::path::Path;

fn main() {
    ullar_logger::init_logger(Path::new("ullar_segul.log")).expect("Failed to initialize logger");
    let cli = Cli::parse();
    match cli {
        Cli::Transpose(transpose_args) => {
            run_transpose(transpose_args).expect("Failed to run transpose")
        }
    }
}

#[derive(Parser)]
#[command(name = crate_name!(), version = crate_version!(), about = crate_description!(), author = crate_authors!())]
enum Cli {
    #[command(
        name = "transpose",
        about = "Transpose sequences from locus alignments to create individual-level reference sequences"
    )]
    Transpose(TransposeArgs),
}

#[derive(Args)]
struct TransposeArgs {
    #[arg(short, long, help = "Input sequence files", required = true)]
    dir: String,
    #[arg(
        short = 'f',
        long,
        help = "Input format (fasta, nexus, phylip)",
        default_value = "fasta",
        value_parser = builder::PossibleValuesParser::new(["fasta", "nexus", "phylip"])
    )]
    input_fmt: String,
    #[arg(
        short,
        long,
        help = "Output directory",
        default_value = "./transposed_sequences"
    )]
    output: String,
}

fn run_transpose(args: TransposeArgs) -> Result<(), Box<dyn std::error::Error>> {
    let input_fmt = args.input_fmt.parse::<InputFmt>()?;
    let files = SeqFileFinder::new(Path::new(&args.dir)).find(&input_fmt);
    let output_dir = Path::new(&args.output);
    SequenceTranspose::new(&input_fmt, &DataType::Dna, output_dir, &OutputFmt::Fasta)
        .transpose(&files);
    Ok(())
}
