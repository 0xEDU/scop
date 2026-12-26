pub mod camera;
pub mod geometry;
pub mod io;
pub mod mesh;
pub mod parser;
pub mod renderer;
pub mod shader;
pub mod viewer;

use std::{env, path::PathBuf, process::ExitCode};

fn run() -> Result<(), String> {
    let mut args = env::args_os().skip(1);
    let path = args
        .next()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("resources/42.obj"));
    if args.next().is_some() {
        return Err("Usage: scop [model.obj]".into());
    }
    let model = parser::load(&path).map_err(|error| match error {
        parser::ObjError::Record { .. } => format!("{}:{error}", path.display()),
        _ => format!("{}: {error}", path.display()),
    })?;
    println!("Model: {}", path.display());
    println!("Positions: {}", model.positions.len());
    println!("Texture coordinates: {}", model.tex_coords.len());
    println!("Normals: {}", model.normals.len());
    println!("Faces: {}", model.face_count);
    println!("Triangles: {}", model.triangles.len());
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
