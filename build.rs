use std::{
    env,
    fs::File,
    io,
    path::{Path, PathBuf},
};

fn expand_gzip(source: &Path, destination: &Path) -> io::Result<()> {
    let input = File::open(source)?;
    let mut decoder = flate2::read::GzDecoder::new(input);
    let mut output = File::create(destination)?;
    io::copy(&mut decoder, &mut output)?;
    Ok(())
}

fn main() {
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("manifest dir"));
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR"));
    for module in ["glyph_outlines", "modifier_outlines", "modifier_block_outlines"] {
        let source = manifest.join("data").join("outlines").join(format!("{module}.rs.gz"));
        let destination = out_dir.join(format!("{module}.rs"));
        println!("cargo:rerun-if-changed={}", source.display());
        expand_gzip(&source, &destination)
            .unwrap_or_else(|error| panic!("failed to expand {}: {error}", source.display()));
    }
}