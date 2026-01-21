use std::fs;

pub fn read_cgroup(pid: u32) -> Option<String> {
    let path = format!("/proc/{}/cgroup", pid);
    fs::read_to_string(path).ok()
}
