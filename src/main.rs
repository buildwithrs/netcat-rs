use clap::Parser;
use netcat_rs::{NCErrors, Options, tcp_listen, tcp_read};

fn main() -> Result<(), NCErrors> {
    println!("implement mini nc(netcat) with Rust");

    let opts = Options::parse();
    println!("options: {:?}", opts);

    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let result = runtime.block_on(async move {
        let result = if opts.listen {
            tcp_listen(&opts.ip, opts.port).await
        } else {
            tcp_read(&opts.ip, opts.port).await
        };
        result
    });

    match result {
        Ok(()) => println!("success to run"),
        Err(e) => eprintln!("failed run nc: {e}"),
    }

    Ok(())
}
