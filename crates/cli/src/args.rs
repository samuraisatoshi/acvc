use std::path::PathBuf;

use acvc_domain::{INVALID_USAGE, Result, coded};
use clap::{Parser, Subcommand, ValueEnum};

#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum Format {
    Json,
    Text,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum ViewKind {
    Full,
    Summary,
    Tree,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Ids {
    Short,
    Full,
}

#[derive(Parser, Debug)]
#[command(name = "acvc", bin_name = "acvc", version)]
pub struct Cli {
    #[arg(long, global = true)]
    pub repo: Option<PathBuf>,
    #[arg(long, global = true, value_enum, default_value_t = Format::Json)]
    pub format: Format,
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    Init,
    Campaign {
        #[command(subcommand)]
        action: CampaignCommand,
    },
    Seed {
        #[arg(long)]
        campaign: Option<String>,
        #[arg(long)]
        path: PathBuf,
        #[arg(long)]
        premise: String,
        #[arg(long = "assumption")]
        assumptions: Vec<String>,
        #[arg(long, default_value = "")]
        intent: String,
        #[arg(long, default_value = "agent")]
        agent: String,
    },
    Materialize {
        #[arg(long)]
        variant: String,
        #[arg(long)]
        into: PathBuf,
    },
    Status {
        #[arg(long)]
        workspace: Option<PathBuf>,
    },
    Record {
        #[arg(long)]
        workspace: Option<PathBuf>,
        #[arg(long, default_value = "mutate")]
        edge: String,
        #[arg(long)]
        premise: String,
        #[arg(long = "assumption")]
        assumptions: Vec<String>,
        #[arg(long)]
        revises: Option<String>,
        #[arg(long, default_value = "")]
        intent: String,
        #[arg(long, default_value = "agent")]
        agent: String,
        #[arg(long = "parent")]
        parents: Vec<String>,
    },
    Score {
        #[arg(long)]
        variant: Option<String>,
        #[arg(long, required_unless_present = "from_trace")]
        key: Option<String>,
        #[arg(long = "metric", required_unless_present = "from_trace")]
        metrics: Vec<String>,
        /// A tlcrs.trace.v1 file, or `-` for stdin; its verdict becomes metrics.
        #[arg(long = "from-trace")]
        from_trace: Option<String>,
    },
    Reject {
        #[arg(long)]
        variant: Option<String>,
        #[arg(long)]
        reason: String,
    },
    Compare {
        left: String,
        right: String,
    },
    FileDiff {
        left: String,
        right: String,
        #[arg(long)]
        path: String,
    },
    Frontier {
        #[arg(long)]
        campaign: Option<String>,
    },
    Recall {
        #[arg(long)]
        campaign: Option<String>,
        #[arg(long)]
        query: String,
    },
    Why {
        variants: Vec<String>,
    },
    Backtrack {
        variant: String,
        #[arg(long)]
        into: Option<PathBuf>,
    },
    Pack,
    Serve {
        #[arg(long, default_value = "127.0.0.1:9419")]
        bind: String,
    },
    Push {
        #[arg(long)]
        to: String,
        #[arg(long)]
        variant: String,
        #[arg(long)]
        campaign: Option<String>,
    },
    Fetch {
        #[arg(long)]
        from: String,
        #[arg(long)]
        variant: String,
        #[arg(long)]
        campaign: Option<String>,
    },
    Promote {
        #[arg(long)]
        variant: String,
        #[arg(long)]
        dest: Option<PathBuf>,
        #[arg(long)]
        git: Option<PathBuf>,
        #[arg(long)]
        force: bool,
        #[arg(long)]
        reason: Option<String>,
    },
    Context {
        #[arg(long)]
        campaign: Option<String>,
        /// full: the whole map (default); summary: frontier, dead ends, what to score; tree: one table of every hypothesis
        #[arg(long, value_enum, default_value_t = ViewKind::Full)]
        view: ViewKind,
        /// Rows per table in summary and tree (default 10 and 50)
        #[arg(long, value_parser = clap::value_parser!(u32).range(1..=100_000))]
        limit: Option<u32>,
        /// Tree only: generations shown from the origin (0 is the origin alone)
        #[arg(long)]
        depth: Option<usize>,
        /// Summary and tree only: short (12+ hex, resolvable) or full 64-hex ids (default short)
        #[arg(long, value_enum)]
        ids: Option<Ids>,
    },
    Guide,
    Assistant {
        #[arg(long)]
        part: Option<String>,
    },
    Spend {
        #[arg(long)]
        campaign: Option<String>,
        #[arg(long)]
        tokens: u64,
        #[arg(long, default_value = "")]
        note: String,
        #[arg(long, default_value = "agent")]
        agent: String,
    },
    Tui,
    Mcp,
    Web {
        #[arg(long, default_value = "127.0.0.1:9420")]
        bind: String,
    },
    Obsidian {
        #[arg(long)]
        vault: Option<PathBuf>,
    },
}

#[derive(Subcommand, Debug)]
pub enum CampaignCommand {
    Create {
        name: String,
        #[arg(long = "metric", required = true)]
        metrics: Vec<String>,
    },
    List,
}

pub fn parse() -> Result<Cli> {
    match Cli::try_parse() {
        Ok(cli) => Ok(cli),
        Err(err)
            if err.kind() == clap::error::ErrorKind::DisplayHelp
                || err.kind() == clap::error::ErrorKind::DisplayVersion =>
        {
            let _ = err.print();
            std::process::exit(0);
        }
        Err(err) => Err(coded(&INVALID_USAGE, err.to_string()).ctx("op", "parse")),
    }
}
