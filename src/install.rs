use colored::Colorize;
use indicatif::{ProgressBar, ProgressStyle};
use rand::prelude::{IndexedRandom, SliceRandom};
use rand::Rng;
use std::thread;
use std::time::Duration;

// Real npm packages with real versions
const NPM_PACKAGES: &[(&str, &str)] = &[
    ("react", "19.1.0"),
    ("react-dom", "19.1.0"),
    ("next", "15.3.3"),
    ("typescript", "5.8.3"),
    ("webpack", "5.99.9"),
    ("vite", "6.3.5"),
    ("express", "5.1.0"),
    ("axios", "1.9.0"),
    ("lodash", "4.17.21"),
    ("moment", "2.30.1"),
    ("dayjs", "1.11.13"),
    ("uuid", "11.1.0"),
    ("zod", "3.25.67"),
    ("dotenv", "16.5.0"),
    ("cors", "2.8.5"),
    ("jsonwebtoken", "9.0.2"),
    ("bcrypt", "6.0.0"),
    ("mongoose", "8.15.1"),
    ("prisma", "6.8.2"),
    ("eslint", "9.28.0"),
    ("prettier", "3.5.3"),
    ("tailwindcss", "4.1.8"),
    ("postcss", "8.5.4"),
    ("autoprefixer", "10.4.21"),
    ("jest", "30.0.2"),
    ("vitest", "3.2.1"),
    ("esbuild", "0.25.4"),
    ("turbo", "2.5.4"),
    ("chalk", "5.4.1"),
    ("commander", "13.1.0"),
    ("inquirer", "12.6.0"),
    ("ora", "8.2.0"),
    ("glob", "11.0.2"),
    ("rimraf", "6.0.1"),
    ("semver", "7.7.2"),
    ("debug", "4.4.1"),
    ("winston", "3.17.0"),
    ("pino", "9.6.0"),
    ("socket.io", "4.8.1"),
    ("redis", "5.0.1"),
    ("pg", "8.16.0"),
    ("mysql2", "3.14.1"),
    ("sequelize", "6.37.7"),
    ("graphql", "16.11.0"),
    ("@apollo/server", "4.11.3"),
    ("@trpc/server", "11.1.3"),
    ("@tanstack/react-query", "5.75.5"),
    ("zustand", "5.0.5"),
    ("immer", "10.1.1"),
    ("framer-motion", "12.12.1"),
    ("@radix-ui/react-dialog", "1.1.14"),
    ("lucide-react", "0.511.0"),
    ("sharp", "0.34.2"),
    ("multer", "2.0.1"),
    ("helmet", "8.1.0"),
    ("compression", "1.8.0"),
    ("cookie-parser", "1.4.7"),
    ("body-parser", "2.2.0"),
    ("nodemon", "3.1.10"),
    ("tsx", "4.19.4"),
    ("@types/node", "22.15.21"),
    ("@types/react", "19.1.4"),
];

// Real pip packages with real versions
const PIP_PACKAGES: &[(&str, &str)] = &[
    ("django", "5.2"),
    ("flask", "3.1.1"),
    ("fastapi", "0.115.12"),
    ("uvicorn", "0.34.2"),
    ("requests", "2.32.3"),
    ("numpy", "2.2.6"),
    ("pandas", "2.2.3"),
    ("scipy", "1.15.3"),
    ("matplotlib", "3.10.3"),
    ("scikit-learn", "1.6.1"),
    ("tensorflow", "2.19.0"),
    ("torch", "2.7.0"),
    ("transformers", "4.52.4"),
    ("celery", "5.5.2"),
    ("redis", "6.2.0"),
    ("sqlalchemy", "2.0.41"),
    ("alembic", "1.15.2"),
    ("pytest", "8.4.0"),
    ("black", "25.1.0"),
    ("ruff", "0.11.12"),
    ("mypy", "1.15.0"),
    ("pydantic", "2.11.3"),
    ("httpx", "0.28.1"),
    ("boto3", "1.38.25"),
    ("pillow", "11.2.1"),
    ("gunicorn", "23.0.0"),
    ("psycopg2-binary", "2.9.10"),
    ("python-dotenv", "1.1.0"),
    ("cryptography", "45.0.3"),
    ("paramiko", "3.5.1"),
    ("beautifulsoup4", "4.13.4"),
    ("scrapy", "2.12.0"),
    ("selenium", "4.32.0"),
    ("rich", "14.0.0"),
    ("click", "8.1.8"),
    ("typer", "0.15.3"),
    ("poetry", "2.1.3"),
    ("pre-commit", "4.2.0"),
    ("tox", "4.27.0"),
    ("coverage", "7.8.2"),
    ("sentry-sdk", "2.29.1"),
];

// Real cargo packages with real versions
const CARGO_PACKAGES: &[(&str, &str)] = &[
    ("serde", "1.0.219"),
    ("tokio", "1.44.2"),
    ("clap", "4.5.38"),
    ("reqwest", "0.12.15"),
    ("anyhow", "1.0.98"),
    ("thiserror", "2.0.12"),
    ("tracing", "0.1.41"),
    ("axum", "0.8.4"),
    ("actix-web", "4.10.2"),
    ("sqlx", "0.8.6"),
    ("diesel", "2.2.10"),
    ("rand", "0.9.1"),
    ("chrono", "0.4.41"),
    ("uuid", "1.17.0"),
    ("regex", "1.11.1"),
    ("hyper", "1.6.0"),
    ("tower", "0.5.2"),
    ("bytes", "1.10.1"),
    ("futures", "0.3.31"),
    ("async-trait", "0.1.88"),
    ("log", "0.4.27"),
    ("env_logger", "0.11.8"),
    ("dotenv", "0.15.0"),
    ("config", "0.15.11"),
    ("rayon", "1.10.0"),
    ("crossbeam", "0.8.4"),
    ("parking_lot", "0.12.3"),
    ("dashmap", "6.1.0"),
    ("itertools", "0.14.0"),
    ("num", "0.4.3"),
    ("base64", "0.22.1"),
    ("sha2", "0.10.9"),
    ("rustls", "0.23.27"),
    ("tonic", "0.13.1"),
    ("prost", "0.13.5"),
    ("serde_json", "1.0.140"),
    ("toml", "0.8.22"),
];

const STEPS: &[&str] = &[
    "Resolving dependency tree",
    "Fetching package metadata",
    "Downloading packages",
    "Verifying checksums",
    "Extracting archives",
    "Linking dependencies",
    "Building native modules",
    "Compiling TypeScript declarations",
    "Running post-install scripts",
    "Generating lockfile",
    "Optimizing dependency graph",
    "Deduplicating packages",
];

pub fn run(count: usize) {
    let mut rng = rand::rng();

    // Collect all packages
    let mut all_packages: Vec<(&str, &str, &str)> = Vec::new();
    for &(name, version) in NPM_PACKAGES {
        all_packages.push((name, version, "npm"));
    }
    for &(name, version) in PIP_PACKAGES {
        all_packages.push((name, version, "pip"));
    }
    for &(name, version) in CARGO_PACKAGES {
        all_packages.push((name, version, "cargo"));
    }

    all_packages.shuffle(&mut rng);
    let packages: Vec<_> = all_packages.into_iter().take(count).collect();
    let total = packages.len();

    println!();
    println!(
        "  {} Resolving dependencies...",
        "●".green()
    );
    thread::sleep(Duration::from_millis(800));

    // Show packages being "installed"
    let pb = ProgressBar::new(total as u64);
    pb.set_style(
        ProgressStyle::default_bar()
            .template("  {spinner:.green} [{bar:40.cyan/blue}] {pos}/{len} {msg}")
            .unwrap()
            .progress_chars("█▓░"),
    );

    for (name, version, registry) in &packages {
        let delay = rng.random_range(30..200);
        thread::sleep(Duration::from_millis(delay));

        let prefix = match *registry {
            "npm" => "📦",
            "pip" => "🐍",
            "cargo" => "🦀",
            _ => "📦",
        };

        pb.set_message(format!("{} {}@{}", prefix, name, version));
        pb.inc(1);
    }

    pb.finish_and_clear();

    // Show installed packages
    println!();
    for (name, version, registry) in &packages {
        let prefix = match *registry {
            "npm" => "📦",
            "pip" => "🐍",
            "cargo" => "🦀",
            _ => "📦",
        };
        println!(
            "  {} {} {}",
            prefix,
            format!("{}@{}", name, version).white(),
            "✓".green()
        );
    }

    // Fake processing steps
    println!();
    let selected_steps: Vec<_> = STEPS.choose_multiple(&mut rng, 4).collect();
    for step in selected_steps {
        let spinner = ProgressBar::new_spinner();
        spinner.set_style(
            ProgressStyle::default_spinner()
                .template("  {spinner:.cyan} {msg}")
                .unwrap(),
        );
        spinner.set_message(format!("{}...", step));
        let steps = rng.random_range(8..25);
        for _ in 0..steps {
            spinner.tick();
            thread::sleep(Duration::from_millis(80));
        }
        spinner.finish_with_message(format!("{} {}", step, "✓".green()));
    }

    // Final summary
    let added = total;
    let sub_deps: usize = rng.random_range(200..2000);
    let install_time: f64 = rng.random_range(5.0..45.0);
    let vulnerabilities: usize = rng.random_range(0..4);

    println!();
    println!(
        "  {} Added {} packages (+{} sub-dependencies) in {:.1}s",
        "✅".to_string(),
        added.to_string().green().bold(),
        sub_deps.to_string().white(),
        install_time
    );

    if vulnerabilities > 0 {
        println!(
            "  {} {} vulnerabilities found (run `bullshit audit` to fix)",
            "⚠️".to_string(),
            vulnerabilities.to_string().yellow().bold()
        );
    } else {
        println!(
            "  {} 0 vulnerabilities found",
            "🔒".to_string()
        );
    }

    println!();
    println!("  {}", "Nothing was actually installed. You're welcome.".dimmed().italic());
    println!();
}
