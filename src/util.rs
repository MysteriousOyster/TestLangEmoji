use std::{fs, path::Path, sync::Arc};

use input_macro::input;

use crate::{Args, Function};

fn add(args: Args) -> String {
    let first = args[0].parse::<i64>().unwrap();
    let second = args[1].parse::<i64>().unwrap();
    let result = first + second;
    result.to_string()
}
fn print(args: Args) -> String {
    for arg in args {
        print!("{arg} ");
    }
    "".into()
}
fn println(args: Args) -> String {
    print(args);
    println!();
    "".into()
}
fn file_delete(args: Args) -> String {
    let res = fs::remove_file(&Path::new(&args[0]));
    match res {
        Ok(_) => "✅".into(),
        Err(e) => format!("{e}"),
    }
}

fn equals(args: Args) -> String {
    if args[0] == args[1] {
        "👍"
    } else {
        "👎"
    }.into()
}

fn greater_than(args: Args) -> String {
    if args[0].parse::<i64>().unwrap() > args[1].parse::<i64>().unwrap() {
        "👍"
    } else {
        "👎"
    }.into()
}

fn less_than(args: Args) -> String {
    if args[0].parse::<i64>().unwrap() < args[1].parse::<i64>().unwrap() {
        "👍"
    } else {
        "👎"
    }.into()
}

fn and(args: Args) -> String {
    if args[0] == "👍" && args[1] == "👍" {
        "👍"
    } else {
        "👎"
    }.into()
}

fn or(args: Args) -> String {
    if args[0] == "👍" || args[1] == "👍" {
        "👍"
    } else {
        "👎"
    }.into()
}

fn not(args: Args) -> String {
    if args[0] == "👍" {
        "👎"
    } else {
        "👍"
    }.into()
}

fn input(args: Args) -> String {
    match args.join(" ") {
        x if x == "" => input!(),
        x => input!("{x}")
    }
}

fn echo(args: Args) -> String {
    args[0].clone()
}

pub fn generate_default_functions() -> Vec<Function> {
    vec![
        Function::new("➕".into(), Arc::new(add)),
        Function::new("📃".into(), Arc::new(print)),
        Function::new("🧻".into(), Arc::new(println)),
        Function::new("📂👉❌".into(), Arc::new(file_delete)),
        Function::new("🟰".into(), Arc::new(equals)),
        Function::new("👆".into(), Arc::new(greater_than)),
        Function::new("🫳".into(), Arc::new(less_than)),
        Function::new("🤌".into(), Arc::new(input)),
        Function::new("🔗".into(), Arc::new(and)),
        Function::new("🪈".into(), Arc::new(or)),
        Function::new("🙂‍↔️".into(), Arc::new(not)),
        Function::new("☝️".into(), Arc::new(echo))
    ]
}
