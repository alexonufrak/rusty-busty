use anyhow::Result;
use clap::{Parser, Subcommand};
use env_logger::Env;
use std::path::PathBuf;

use vm_core::{Vm, VmConfig};
use snapshot::{capture_snapshot, restore_snapshot};

#[derive(Parser)]
#[command(name = "rusty-busty")]
#[command(about = "A lightweight VM with encrypted snapshots", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
    
    #[arg(short, long, action = clap::ArgAction::Count)]
    verbose: u8,
}

#[derive(Subcommand)]
enum Commands {
    /// Create and run a new VM
    Create {
        /// Path to Linux kernel image
        #[arg(short, long)]
        kernel: PathBuf,
        
        /// Path to disk image (optional)
        #[arg(short, long)]
        disk: Option<PathBuf>,
        
        /// Memory size in MB (default: 2048)
        #[arg(short, long, default_value = "2048")]
        memory: u32,
        
        /// Number of vCPUs (default: 2)
        #[arg(short = 'c', long, default_value = "2")]
        vcpus: u8,
        
        /// Kernel command line
        #[arg(short = 'a', long, default_value = "console=ttyS0 reboot=k panic=1")]
        cmdline: String,
    },
    
    /// Take a snapshot of a running VM
    Snapshot {
        /// Output file path for the snapshot
        #[arg(short, long)]
        output: PathBuf,
        
        /// Password for encryption (will prompt if not provided)
        #[arg(short, long)]
        password: Option<String>,
    },
    
    /// Restore a VM from snapshot
    Restore {
        /// Path to snapshot file
        #[arg(short, long)]
        snapshot: PathBuf,
        
        /// Password for decryption (will prompt if not provided)
        #[arg(short, long)]
        password: Option<String>,
        
        /// Run the VM immediately after restoration
        #[arg(short, long)]
        run: bool,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    
    // Initialize logger
    let log_level = match cli.verbose {
        0 => "info",
        1 => "debug",
        _ => "trace",
    };
    env_logger::Builder::from_env(Env::default().default_filter_or(log_level))
        .init();
    
    match cli.command {
        Commands::Create {
            kernel,
            disk,
            memory,
            vcpus,
            cmdline,
        } => {
            create_vm(kernel, disk, memory, vcpus, cmdline)?;
        }
        Commands::Snapshot { output, password } => {
            take_snapshot(output, password)?;
        }
        Commands::Restore {
            snapshot,
            password,
            run,
        } => {
            restore_vm(snapshot, password, run)?;
        }
    }
    
    Ok(())
}

fn create_vm(
    kernel: PathBuf,
    disk: Option<PathBuf>,
    memory: u32,
    vcpus: u8,
    cmdline: String,
) -> Result<()> {
    log::info!("Creating VM with {} MB RAM and {} vCPUs", memory, vcpus);
    
    let config = VmConfig {
        memory_size_mb: memory,
        vcpu_count: vcpus,
        kernel_path: kernel,
        disk_path: disk,
        kernel_cmdline: cmdline,
    };
    
    let mut vm = Vm::new(config)?;
    
    log::info!("Starting VM...");
    vm.run()?;
    
    log::info!("VM execution completed");
    Ok(())
}

fn take_snapshot(output: PathBuf, password: Option<String>) -> Result<()> {
    // In a real implementation, we'd need to connect to a running VM
    // For MVP, we'll create a test VM and snapshot it
    log::warn!("Note: This MVP creates a test VM for snapshotting");
    
    let password = password.unwrap_or_else(|| {
        rpassword::prompt_password("Enter snapshot password: ")
            .expect("Failed to read password")
    });
    
    // Create a minimal test VM
    let config = VmConfig {
        memory_size_mb: 2048,
        vcpu_count: 2,
        kernel_path: PathBuf::from("/tmp/test-kernel"),  // Placeholder
        disk_path: None,
        kernel_cmdline: "console=ttyS0".to_string(),
    };
    
    // Note: This will fail without a real kernel
    // In production, we'd connect to an existing VM
    let mut vm = Vm::new(config)
        .map_err(|e| anyhow::anyhow!("Failed to create test VM: {}", e))?;
    
    capture_snapshot(&mut vm, &password, &output)?;
    
    log::info!("Snapshot saved to {:?}", output);
    Ok(())
}

fn restore_vm(snapshot: PathBuf, password: Option<String>, run: bool) -> Result<()> {
    let password = password.unwrap_or_else(|| {
        rpassword::prompt_password("Enter snapshot password: ")
            .expect("Failed to read password")
    });
    
    let mut vm = restore_snapshot(&snapshot, &password)?;
    
    if run {
        log::info!("Starting restored VM...");
        vm.run()?;
        log::info!("VM execution completed");
    } else {
        log::info!("VM restored successfully (use --run to start it)");
    }
    
    Ok(())
}

// Helper module for password input
mod rpassword {
    use std::io::{self, Write};
    
    pub fn prompt_password(prompt: &str) -> io::Result<String> {
        print!("{}", prompt);
        io::stdout().flush()?;
        
        let mut password = String::new();
        io::stdin().read_line(&mut password)?;
        
        Ok(password.trim().to_string())
    }
}