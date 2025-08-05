use sysinfo::System;

pub fn get_system_resource() -> String {
    let mut sys = System::new_all();
    sys.refresh_all();

    let cpu_usage = sys.global_cpu_info().cpu_usage();

    let total_mem = sys.total_memory() / 1024; // MB
    let used_mem = (sys.total_memory() - sys.available_memory()) / 1024; // MB

    format!(
        "CPU Usage: {:.1}%, Memory: {}/{} MB",
        cpu_usage, used_mem, total_mem
    )
}