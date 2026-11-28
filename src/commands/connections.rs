use std::process::Command;

fn general(args: &[&str]) {
    let mut cmd = Command::new("nmcli");
    cmd.env("LC_ALL", "C");
    cmd.args(args);

    let output = cmd.output().expect("Error in the Kernal process");

    if output.status.success() {
        print!("{}", String::from_utf8_lossy(&output.stdout).into_owned());
    } else {
        eprint!("{}", String::from_utf8_lossy(&output.stderr).into_owned());
    }
}
fn out (args: &[&str]) -> String {
    let mut cmd = Command::new("nmcli");
    cmd.env("LC_ALL", "C");
    cmd.args(args);

    let output = cmd.output().expect("Error in the Kernal process");
    if output.status.success() {
        String::from_utf8_lossy(&output.stdout).into_owned()
    } else {
         String::from_utf8_lossy(&output.stderr).into_owned()
    }
}


// Connection Management nmcli

pub fn list(active: bool, fields: Option<String>) {
    let mut args: Vec<&str> = Vec::new();
    if let Some(f) = &fields {
        args.push("-f");
        args.push(f);
    }

    args.push("connection");
    args.push("show");

    if active {
        args.push("--active");
    }

    general(&args);
}

pub fn of_connection(id: &str, i: bool) {
    let mut args: Vec<&str> = Vec::new();

    args.push("connection");
    if i {
        args.push("up");
    } else {
        args.push("down");
    }
    args.push(id);

    general(&args);
}

pub fn delete_cn(id: &str) {
    general(&["connection", "delete", id]);
}

pub fn clone_cn(id: String, name: String) {
    general(&["connection", "clone", &id, &name]);
}

pub fn dns_cn (id: &str, ip: &str) {
    general(&["connection", "modify", id, "ipv4.dns", ip ]);
}

pub fn status_cn(){
    general(&["general", "status"]);
    general(&["networking", "connectivity", "check"]);
}
pub fn device_cn (){
    general(&["device", "status"]);
}
pub fn watch_cn(){
    general(&["monitor"]);
}
pub fn air_cn () {
    let data = out(&["networking"]);

    if data.trim() == "enabled" {
        println!("Airplane mode ON");
        general(&["networking", "off"]);
    } else {
        println!("Airplane mode OFF");
        general(&["networking", "on"]);
    }
}
pub fn changename_cn (id: &str, name: &str) {
    general(&["connection", "modify", id, "connection.id", name]);
}