use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Parser)]
#[command(name = "tools_apak", about = "Annelids APAK inspector/extractor (WIP)")]
struct Cli {
    #[command(subcommand)]
    cmd: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Show basic APAK header info
    Info { pak: PathBuf },
    /// Extract embedded known assets (webp/png/ogg) by carving
    Carve {
        pak: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
    },
    /// Dump printable strings to a text file
    Strings {
        pak: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
        #[arg(long, default_value_t = 5)]
        min_len: usize,
    },
    /// Extract map index records (best-effort, based on observed format)
    MapsIndex {
        pak: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
    },
}

#[derive(Debug, Serialize)]
struct PakInfo {
    file: String,
    size: usize,
    magic: String,
    count: u32,
    flags: u32,
    reserved: u32,
}

fn read_u32_le(data: &[u8], off: usize) -> u32 {
    u32::from_le_bytes(data[off..off + 4].try_into().unwrap())
}

fn load(path: &Path) -> Result<Vec<u8>> {
    fs::read(path).with_context(|| format!("failed to read {}", path.display()))
}

fn info(pak: &Path) -> Result<PakInfo> {
    let data = load(pak)?;
    if data.len() < 16 || &data[0..4] != b"APAK" {
        bail!("not an APAK file: {}", pak.display());
    }
    Ok(PakInfo {
        file: pak.display().to_string(),
        size: data.len(),
        magic: "APAK".into(),
        count: read_u32_le(&data, 4),
        flags: read_u32_le(&data, 8),
        reserved: read_u32_le(&data, 12),
    })
}

fn carve(pak: &Path, out: &Path) -> Result<()> {
    let data = load(pak)?;
    fs::create_dir_all(out)?;
    let mut webp = 0usize;
    let mut png = 0usize;
    let mut ogg = 0usize;

    // WEBP (RIFF....WEBP)
    let mut i = 0usize;
    while i + 12 <= data.len() {
        if &data[i..i + 4] == b"RIFF" && &data[i + 8..i + 12] == b"WEBP" {
            let size = read_u32_le(&data, i + 4) as usize + 8;
            if size > 20 && i + size <= data.len() {
                fs::write(out.join(format!("webp_{webp:04}.webp")), &data[i..i + size])?;
                webp += 1;
                i += size;
                continue;
            }
        }
        i += 1;
    }

    // PNG
    let sig = b"\x89PNG\r\n\x1a\n";
    let mut i = 0usize;
    while let Some(pos) = data[i..].windows(sig.len()).position(|w| w == sig) {
        let start = i + pos;
        if let Some(end_rel) = data[start..].windows(8).position(|w| w == b"IEND\xaeB`\x82") {
            let end = start + end_rel + 8;
            fs::write(out.join(format!("png_{png:04}.png")), &data[start..end])?;
            png += 1;
            i = end;
        } else {
            i = start + 1;
        }
    }

    // OGG (page-based carve)
    let mut i = 0usize;
    while i < data.len() {
        if i + 4 <= data.len() && &data[i..i + 4] == b"OggS" {
            let start = i;
            let mut j = i;
            let mut ok = false;
            while j + 27 <= data.len() && &data[j..j + 4] == b"OggS" {
                let nsegs = data[j + 26] as usize;
                if j + 27 + nsegs > data.len() { break; }
                let body: usize = data[j + 27..j + 27 + nsegs].iter().map(|b| *b as usize).sum();
                let next = j + 27 + nsegs + body;
                let eos = data[j + 5] & 0x04 != 0;
                j = next;
                ok = true;
                if eos || j > data.len() { break; }
            }
            if ok && j > start + 32 {
                fs::write(out.join(format!("ogg_{ogg:04}.ogg")), &data[start..j.min(data.len())])?;
                ogg += 1;
                i = j;
                continue;
            }
        }
        i += 1;
    }

    println!("carved: webp={webp} png={png} ogg={ogg} -> {}", out.display());
    Ok(())
}

fn dump_strings(pak: &Path, out: &Path, min_len: usize) -> Result<()> {
    let data = load(pak)?;
    let mut cur: Vec<u8> = Vec::new();
    let mut strings: Vec<String> = Vec::new();
    for &b in &data {
        if (0x20..=0x7e).contains(&b) {
            cur.push(b);
        } else {
            if cur.len() >= min_len {
                strings.push(String::from_utf8_lossy(&cur).to_string());
            }
            cur.clear();
        }
    }
    if cur.len() >= min_len {
        strings.push(String::from_utf8_lossy(&cur).to_string());
    }
    fs::write(out, strings.join("\n"))?;
    println!("strings: {} -> {}", strings.len(), out.display());
    Ok(())
}

#[derive(Debug, Serialize)]
struct MapRecord {
    label: String,
    path: String,
    offset: usize,
}

fn maps_index(pak: &Path, out: &Path) -> Result<()> {
    let data = load(pak)?;
    let needle = b"/maps/";
    let mut records = Vec::new();
    let mut i = 0usize;
    while i + needle.len() <= data.len() {
        if &data[i..i + needle.len()] == needle {
            // read path
            let mut end = i;
            while end < data.len() {
                let b = data[end];
                if b.is_ascii_alphanumeric() || b == b'/' || b == b'_' || b == b'-' {
                    end += 1;
                } else {
                    break;
                }
            }
            let path = String::from_utf8_lossy(&data[i..end]).to_string();
            // look back for a display label
            let start = i.saturating_sub(80);
            let window = &data[start..i];
            let mut label = String::new();
            let mut cur: Vec<u8> = Vec::new();
            for &b in window {
                if b.is_ascii_alphanumeric() || b == b' ' || b == b'-' || b == b'_' {
                    cur.push(b);
                } else {
                    if cur.len() >= 3 {
                        label = String::from_utf8_lossy(&cur).trim().to_string();
                    }
                    cur.clear();
                }
            }
            if cur.len() >= 3 {
                label = String::from_utf8_lossy(&cur).trim().to_string();
            }
            records.push(MapRecord { label, path, offset: i });
            i = end;
        } else {
            i += 1;
        }
    }
    fs::write(out, serde_json::to_string_pretty(&records)?)?;
    println!("map records: {} -> {}", records.len(), out.display());
    Ok(())
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.cmd {
        Command::Info { pak } => {
            let info = info(&pak)?;
            println!("{}", serde_json::to_string_pretty(&info)?);
        }
        Command::Carve { pak, out } => carve(&pak, &out)?,
        Command::Strings { pak, out, min_len } => dump_strings(&pak, &out, min_len)?,
        Command::MapsIndex { pak, out } => maps_index(&pak, &out)?,
    }
    Ok(())
}
