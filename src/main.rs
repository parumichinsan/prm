
use clap::{Parser, Subcommand};
use std::fs;
use std::path::Path;
use std::process::Command;

use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct ProjectConfig {
    project: Project,
}

#[derive(Debug, Deserialize)]
struct Project {
    name: String,
    version: String,
}

#[derive(Parser)]
#[command(
    name = "prm",
    version,
    about = "PRM - Project and Runtime Manager"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    Init,
    Build,
    Run,
    Info,
    Check,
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

fn info_project() -> Result<(), String> {
    let config = load_project()?;

    let git_status = if Path::new(".git").exists() {
        "Initialized"
    } else {
        "Not initialized"
    };

    println!("PRM Project Information");
    println!("Name:    {}", config.project.name);
    println!("Version: {}", config.project.version);
    println!("Git:     {}", git_status);

    Ok(())
}

fn check_project() -> Result<(), String> {
    let config = validate_project()?;

    println!("Project check passed!");
    println!("Name: {}", config.project.name);
    println!("Version: {}", config.project.version);

    Ok(())
}

fn load_project() -> Result<ProjectConfig, String> {
    let content = fs::read_to_string("prm.toml")
        .map_err(|e| format!("prm.tomlを読み込めません: {e}"))?;

    let config: ProjectConfig = toml::from_str(&content)
        .map_err(|e| format!("prm.tomlの形式が不正です: {e}"))?;

    Ok(config)
}

fn build_project() -> Result<(), String> {
    let config = validate_project()?;

    println!("Building project: {}", config.project.name);
    println!("Version: {}", config.project.version);
    println!("Project validation passed.");

    // TODO: ここにコンパイル処理を実装する

    Ok(())
}

fn validate_project() -> Result<ProjectConfig, String> {
    let config = load_project()?;

    if config.project.name.trim().is_empty() {
        return Err("プロジェクト名が空です".to_string());
    }

    if config.project.version.trim().is_empty() {
        return Err("バージョンが空です".to_string());
    }

    if !Path::new("src/main.prm").exists() {
        return Err("src/main.prm が見つかりません".to_string());
    }

    Ok(config)
}

fn main() {
    let cli = Cli::parse();

    let result: Result<(), String> = match cli.command {
        Some(Commands::Init) => {
            init_project().map_err(|e| e.to_string())
        }
        Some(Commands::Build) => build_project(),
        Some(Commands::Run) => {
            println!("Running project...");
            Ok(())
        }
        Some(Commands::Info) => info_project(),
        Some(Commands::Check) => check_project(),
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
