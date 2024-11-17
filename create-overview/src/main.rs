/*

Tool for profiling the solutions for all days and generating an overview.

*/

mod stat;
use stat::Stat;

use std::{env, error, fs, io, path, process, thread, time};

use std::io::{Read, Seek, SeekFrom};

use itertools::Itertools;
use sysconf::raw::{sysconf, SysconfVariable};

/*----------------- Process Execution -----------------------------------------*/

fn cargo_build(path: &path::PathBuf) -> Result<(), Box<dyn error::Error>> {
    let compile_output = process::Command::new("cargo")
        .current_dir(&path)
        .args(["build", "--release"])
        .output()?;

    if !compile_output.status.success() {
        let err_msg = format!(
            "failed to compile {} with error:\n\n{:?}",
            path.display(),
            compile_output
        );
        return Err(err_msg.into());
    }

    Ok(())
}

fn cargo_clean(path: &path::PathBuf) -> Result<(), Box<dyn error::Error>> {
    let clean_output = process::Command::new("cargo")
        .current_dir(&path)
        .args(["clean"])
        .output()?;

    if !clean_output.status.success() {
        let err_msg = format!(
            "failed to clean {} with error:\n\n{:?}",
            path.display(),
            clean_output
        );
        return Err(err_msg.into());
    }

    Ok(())
}

fn run_program(
    program_path: &path::PathBuf,
    input_path: &path::PathBuf,
) -> Result<(Vec<Stat>, f64), Box<dyn error::Error>> {
    let mut uptime_file = fs::File::open("/proc/uptime")?;

    let mut child = process::Command::new(program_path)
        .args([input_path])
        .spawn()?;

    let mut proc_pid_stat_file = fs::File::open(format!("/proc/{}/stat", child.id()))?;

    let mut proc_pid_stats_bytes: Vec<_> = vec![];

    while child.try_wait()?.is_none() {
        let mut buff = [0; 512];

        proc_pid_stat_file.read(&mut buff)?;
        proc_pid_stat_file.seek(SeekFrom::Start(0))?;

        proc_pid_stats_bytes.push(buff);

        thread::sleep(time::Duration::from_millis(10));
    }

    let mut uptime_string = String::new();
    uptime_file.read_to_string(&mut uptime_string)?;

    let endtime: f64 = uptime_string
        .split(" ")
        .map(|s| s.replace("\n", "").parse::<f64>())
        .collect::<Vec<_>>()[0]
        .clone()?;

    let output = child.try_wait()?.ok_or("child.try_wait")?;
    if !output.success() {
        let err_msg = format!(
            "{} terminated with non-zero error code\n\n{:?}",
            program_path.display(),
            output
        );
        return Err(err_msg.into());
    }

    proc_pid_stats_bytes
        .into_iter()
        .map(|bytes| Stat::from_bytes(&bytes))
        .fold(
            Ok((Vec::new(), endtime)),
            |stats_acc_res, stat_res| match (stats_acc_res, stat_res) {
                (Err(e), _) | (_, Err(e)) => Err(e),
                (Ok((mut stats_acc, _)), Ok(stat)) => {
                    stats_acc.push(stat);
                    Ok((stats_acc, endtime))
                }
            },
        )
}

fn profile_day(path: path::PathBuf) -> Result<(Vec<Stat>, f64), Box<dyn error::Error>> {
    let day = path.file_name().unwrap().to_str().unwrap().to_string();

    eprint!("[{}] compiling", day);
    cargo_build(&path)?;
    eprintln!("  done");

    eprint!("[{}] running", day);
    let mut program_path = path.clone();
    program_path.push("target");
    program_path.push("release");
    program_path.push(&day);
    let mut input_path = path.clone();
    input_path.push("input.txt");
    let program_stats = run_program(&program_path, &input_path)?;
    eprintln!("    done");

    eprint!("[{}] cleaning", day);
    cargo_clean(&path)?;
    eprintln!("   done");

    Ok(program_stats)
}

/*----------------- Main ------------------------------------------------------*/

fn main() -> Result<(), Box<dyn error::Error>> {
    // get the path of this years advent of code repository
    // returns the path to "./target/release/../../../"
    let advent_of_code_path = env::current_exe()?
        .ancestors()
        .nth(4)
        .map(|e| e.to_path_buf())
        .ok_or("Was not able to find parent directory")?;

    let paths_of_days: Vec<path::PathBuf> = fs::read_dir(advent_of_code_path)?
        .filter(|res| {
            if let Ok(directory_entry) = res {
                if let Some(directory_name) = directory_entry.file_name().to_str() {
                    return directory_name.to_string().starts_with("day");
                }
            }
            false
        })
        .map(|res| res.map(|e| e.path()))
        .collect::<Result<Vec<path::PathBuf>, io::Error>>()?;

    // for day_path in paths_of_days.into_iter().sorted().rev() {
    //     let (stats, endtime) = profile_day(day_path.clone())?;

    //     let vsize_max = stats.iter().map(|stat| stat.vsize).max().unwrap();
    //     let num_threads_max = stats.iter().map(|stat| stat.num_threads).max().unwrap();
    //     let utime_max = stats.iter().map(|stat| stat.utime).max().unwrap();
    //     let stime_max = stats.iter().map(|stat| stat.stime).max().unwrap();

    //     let clock_rate = sysconf(SysconfVariable::ScClkTck).unwrap() as f64;

    //     let starttime = stats.iter().map(|stat| stat.starttime).max().unwrap();
    //     let realtime = endtime - (starttime as f64 / clock_rate);

    //     println!("{}", day_path.display());

    //     println!("running time:            {:.2}s", realtime);
    //     println!(
    //         "peak memory usage:       {:.2}MiB",
    //         vsize_max as f64 / 1048576.
    //     );
    //     println!("peak num threads:        {:.2}", num_threads_max);
    //     println!(
    //         "scheduled in usermode:   {:.2}s",
    //         utime_max as f64 / clock_rate
    //     );
    //     println!(
    //         "scheduled in kernelmode: {:.2}s",
    //         stime_max as f64 / clock_rate
    //     );
    // }

    let results: Vec<_> = paths_of_days
        .into_iter()
        .sorted()
        .map(|day_path| {
            let (stats, endtime) = profile_day(day_path.clone()).unwrap();

            let clock_rate = sysconf(SysconfVariable::ScClkTck).unwrap() as f64;

            let vsize_max = stats.iter().map(|stat| stat.vsize).max().unwrap() as f64 / 1048576.;

            let num_threads_max = stats.iter().map(|stat| stat.num_threads).max().unwrap();

            let utime_max = stats.iter().map(|stat| stat.utime).max().unwrap() as f64 / clock_rate;
            let stime_max = stats.iter().map(|stat| stat.stime).max().unwrap() as f64 / clock_rate;

            let starttime =
                stats.iter().map(|stat| stat.starttime).max().unwrap() as f64 / clock_rate;
            let realtime = endtime - starttime;

            (
                day_path,
                realtime,
                vsize_max,
                num_threads_max,
                utime_max,
                stime_max,
            )
        })
        .collect();

    results.iter().for_each(
        |(day_path, realtime, vsize_max, num_threads_max, utime_max, stime_max)| {
            println!("{}", day_path.display());
            println!("running time:            {:.2}s", realtime);
            println!("peak memory usage:       {:.2}MiB", vsize_max);
            println!("peak num threads:        {:.2}", num_threads_max);
            println!("scheduled in usermode:   {:.2}s", utime_max);
            println!("scheduled in kernelmode: {:.2}s", stime_max);
        },
    );

    Ok(())
}
