use clap::Parser;
use thiserror::Error;
use tokio::io;

pub mod tcp;
pub mod udp;

pub use tcp::{tcp_listen, tcp_read};

#[derive(Debug, Parser)]
#[command(name = "mini-nc")]
pub struct Options {
    #[arg(short = 'l', long = "listen")]
    pub listen: bool,
    #[arg(short = 't', long = "tcp")]
    pub tcp: bool,

    #[arg(short = 'u', long = "udp")]
    pub udp: bool,

    pub ip: String,
    pub port: u16,
}

#[derive(Debug, Error)]
pub enum NCErrors {
    #[error("{0}")]
    IOError(#[from] io::Error),
}
