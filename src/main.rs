use std::fs::File;
use std::{env};
use std::process::exit;

mod solver;
use solver::Solver;

#[cfg(test)]
mod tests {
    use std::fs::{self, DirEntry};

use super::*;
    fn test_single_file(file: DirEntry) -> Result<(), Box<dyn std::error::Error>> {
        println!("Testing file: {}", file.path().display());
        Solver::from(File::open(file.path())?).solve()?;
        Ok(())
    }

    fn test_difficulty(size_dir: DirEntry) -> Result<(), Box<dyn std::error::Error>> {
        for file in fs::read_dir(size_dir.path())? {
            test_single_file(file?)?;
        }
        Ok(())
    }
    
    #[test]
    fn test_all_files() -> Result<(), Box<dyn std::error::Error>> {
        for size_dir in fs::read_dir("boards")? {
            test_difficulty(size_dir?)?;
        }

        Ok(())
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input_file_name = env::args().nth(1).unwrap_or_else(|| {
        let arg0 = env::args().next().unwrap_or_else(|| "nonogram-solver".to_string());
        eprintln!("Usage: {} <input_file>", arg0);
        exit(1);
    });

    let input_file = File::open(&input_file_name).unwrap_or_else(|_| {
        eprintln!("Failed to open file: {}", input_file_name);
        exit(1);
    });

    let mut solver = Solver::from(input_file);
    solver.solve()?;

    Ok(())
}
