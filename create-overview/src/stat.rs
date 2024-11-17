/*----------------- /proc/{PID}/stat ------------------------------------------*/

use std::{error, str};

// Struct representing the output of /proc/{PID}/stat.
// for details on each field see 'man proc_pid_stat'
#[derive(Debug)]
pub struct Stat {
    // _pid: usize,
    // _comm: String,
    // _state: String,
    // _ppid: usize,
    // _pgrp: usize,
    // _session: usize,
    // _tty_nr: usize,
    // _tpgid: usize,
    // _flags: usize,
    // _minflt: usize,
    // _cminflt: usize,
    // _majflt: usize,
    // _cmajflt: usize,
    pub utime: usize,
    pub stime: usize,
    // _cutime: usize,
    // _cstime: usize,
    // _priority: usize,
    // _nice: usize,
    pub num_threads: usize,
    // _itrealvalue: usize,
    pub starttime: usize,
    pub vsize: usize,
    // _rss: usize,
    // _rsslim: usize,
    // _startcode: usize,
    // _endcode: usize,
    // _startstack: usize,
    // _kstkesp: usize,
    // _kstkeip: usize,
    // _signal: usize,
    // _blocked: usize,
    // _sigignore: usize,
    // _sigcatch: usize,
    // _wchan: usize,
    // _nswap: usize,
    // _cnswap: usize,
    // _exit_signal: usize,
    // _processor: usize,
    // _rt_priority: usize,
    // _policy: usize,
    // _delayacct_blkio_tricks: usize,
    // _guest_time: usize,
    // _cguest_time: usize,
    // _start_data: usize,
    // _end_data: usize,
    // _start_brk: usize,
    // _arg_start: usize,
    // _arg_end: usize,
    // _env_start: usize,
    // _env_end: usize,
    // _exit_code: usize,
}

impl Stat {
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Box<dyn error::Error>> {
        //remove trailing nullbytes and newlines
        let stat_line = str::from_utf8(bytes)?.replace("\0", "").replace("\n", "");

        // split into individual stats
        let stat_entries: Vec<_> = stat_line.split(" ").collect();

        // let _pid = stat_entries[0].parse()?;
        // let _comm = stat_entries[1].to_string();
        // let _state = stat_entries[2].to_string();
        // let _ppid = stat_entries[3].parse()?;
        // let _pgrp = stat_entries[4].parse()?;
        // let _session = stat_entries[5].parse()?;
        // let _tty_nr = stat_entries[6].parse()?;
        // let _tpgid = stat_entries[7].parse()?;
        // let _flags = stat_entries[8].parse()?;
        // let _minflt = stat_entries[9].parse()?;
        // let _cminflt = stat_entries[10].parse()?;
        // let _majflt = stat_entries[11].parse()?;
        // let _cmajflt = stat_entries[12].parse()?;
        let utime = stat_entries[13].parse()?;
        let stime = stat_entries[14].parse()?;
        // let _cutime = stat_entries[15].parse()?;
        // let _cstime = stat_entries[16].parse()?;
        // let _priority = stat_entries[17].parse()?;
        // let _nice = stat_entries[18].parse()?;
        let num_threads = stat_entries[19].parse()?;
        // let _itrealvalue = stat_entries[20].parse()?;
        let starttime = stat_entries[21].parse()?;
        let vsize = stat_entries[22].parse()?;
        // let _rss = stat_entries[23].parse()?;
        // let _rsslim = stat_entries[24].parse()?;
        // let _startcode = stat_entries[25].parse()?;
        // let _endcode = stat_entries[26].parse()?;
        // let _startstack = stat_entries[27].parse()?;
        // let _kstkesp = stat_entries[28].parse()?;
        // let _kstkeip = stat_entries[29].parse()?;
        // let _signal = stat_entries[30].parse()?;
        // let _blocked = stat_entries[31].parse()?;
        // let _sigignore = stat_entries[32].parse()?;
        // let _sigcatch = stat_entries[33].parse()?;
        // let _wchan = stat_entries[34].parse()?;
        // let _nswap = stat_entries[35].parse()?;
        // let _cnswap = stat_entries[36].parse()?;
        // let _exit_signal = stat_entries[37].parse()?;
        // let _processor = stat_entries[38].parse()?;
        // let _rt_priority = stat_entries[39].parse()?;
        // let _policy = stat_entries[40].parse()?;
        // let _delayacct_blkio_tricks = stat_entries[41].parse()?;
        // let _guest_time = stat_entries[42].parse()?;
        // let _cguest_time = stat_entries[43].parse()?;
        // let _start_data = stat_entries[44].parse()?;
        // let _end_data = stat_entries[45].parse()?;
        // let _start_brk = stat_entries[46].parse()?;
        // let _arg_start = stat_entries[47].parse()?;
        // let _arg_end = stat_entries[48].parse()?;
        // let _env_start = stat_entries[49].parse()?;
        // let _env_end = stat_entries[50].parse()?;
        // let _exit_code = stat_entries[51].parse()?;

        Ok(Stat {
            // _pid,
            // _comm,
            // _state,
            // _ppid,
            // _pgrp,
            // _session,
            // _tty_nr,
            // _tpgid,
            // _flags,
            // _minflt,
            // _cminflt,
            // _majflt,
            // _cmajflt,
            utime,
            stime,
            // _cutime,
            // _cstime,
            // _priority,
            // _nice,
            num_threads,
            // _itrealvalue,
            starttime,
            vsize,
            // _rss,
            // _rsslim,
            // _startcode,
            // _endcode,
            // _startstack,
            // _kstkesp,
            // _kstkeip,
            // _signal,
            // _blocked,
            // _sigignore,
            // _sigcatch,
            // _wchan,
            // _nswap,
            // _cnswap,
            // _exit_signal,
            // _processor,
            // _rt_priority,
            // _policy,
            // _delayacct_blkio_tricks,
            // _guest_time,
            // _cguest_time,
            // _start_data,
            // _end_data,
            // _start_brk,
            // _arg_start,
            // _arg_end,
            // _env_start,
            // _env_end,
            // _exit_code,
        })
    }
}
