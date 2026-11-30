
use clap::{Parser, Subcommand};
use std::fs;
use std::path::Path;
use std::process::Command;

#[derive(Parser)]
#[command(
    name = "prm",
    version = "0.1.0",
    about = "PRM - Project and Runtime Manager"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize a project in the current directory
    Init,

    /// Build the current project
    Build,

    /// Run the current project
    Run,
}

fn init_project() -> std::io::Result<()> {
    let current_dir = std::env::current_dir()?;

    let project_name = current_dir
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("my-project");

    if Path::new("prm.toml").exists() {
        println!("PRM project already exists.");
        return Ok(());
    }

    fs::create_dir_all("src")?;

    let config = format!(
        "[project]\nname = \"{}\"\nversion = \"0.1.0\"\n",
        project_name
    );

    fs::write("prm.toml", config)?;

    fs::write(
        "src/main.prm",
        "// PRM main file\n",
    )?;

    fs::write(
        "README.md",
        format!("# {}\n\nA PRM project.\n", project_name),
    )?;

    println!("Initialized project: {}", project_name);


    fs::write(
        ".gitignore",
        "/target/\n*.tmp\n.vscode/\n.idea/\n",
    )?;

    init_git()?;

    Ok(())

}

fn init_git() -> std::io::Result<()> {
    if Path::new(".git").exists() {
        println!("Git repository already exists.");
        return Ok(());
    }

    let status = Command::new("git")
        .arg("init")
        .status()
        .map_err(|error| {
            std::io::Error::new(
                std::io::ErrorKind::Other,
                format!("Gitの実行に失敗: {error}"),
            )
        })?;

    if !status.success() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::Other,
            "Gitの初期化に失敗しました",
        ));
    }

    println!("Initialized Git repository.");

    Ok(())
}

fn main() {
    let cli = Cli::parse();

    let result = match cli.command {
        Some(Commands::Init) => init_project(),
        Some(Commands::Build) => {
            println!("Building project...");
            Ok(())
        }
        Some(Commands::Run) => {
            println!("Running project...");
            Ok(())
        }
        None => {
            println!("PRM - Project and Runtime Manager");
            println!("Use --help to see available commands.");
            Ok(())
        }
    };

    if let Err(error) = result {
        eprintln!("Error: {}", error);
        std::process::exit(1);
    }
}
