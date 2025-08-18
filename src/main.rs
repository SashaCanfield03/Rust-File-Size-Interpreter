use std::{char::ToLowercase, env};

enum FileSize {
    Bytes(u64),
    Kilobytes(f64),
    Megabytes(f64),
    Gigabytes(f64),
}

impl FileSize {
    
    fn from_bytes(size: u64) -> Self {
        if size<1_000 {
            FileSize::Bytes(size)
        } else if size<1_000_000 {
            FileSize::Kilobytes(size as f64 / 1_000.0)
        } else if size<1_000_000_000 {
            FileSize::Megabytes(size as f64 / 1_000_000.0)
        } else {
            FileSize::Gigabytes(size as f64 / 1_000_000_000.0)
        }
    }

    fn to_bytes(&self) -> u64{
        match self {
            FileSize::Bytes(bytes) => *bytes,
            FileSize::Kilobytes(kilobytes) => (*kilobytes*1_000.0) as u64,
            FileSize::Megabytes(megabytes) => (*megabytes*1_000_000.0) as u64,
            FileSize::Gigabytes(gigabytes) => (*gigabytes*1_000_000_000.0) as u64
        }
    }

    fn debug(&self) {

        println!("Sizes: {{ bytes: \"{} bytes\", kilobytes: \"{} kilobytes\", megabytes: \"{} megabytes\", gigabytes: \"{} gigabytes\" }}", self.to_bytes(), self.to_bytes()/1_000, self.to_bytes()/1_000_000, self.to_bytes()/1_000_000_000);
    }
    
}

fn format_size(size: u64) -> String {
    let filesize: FileSize = match size {
        0..=999 => FileSize::Bytes(size),
        1000..=999_999 => FileSize::Kilobytes(size as f64 / 1000.0),
        1_000_000..=999_999_999 => FileSize::Megabytes(size as f64 / 1_000_000.0),
        _ => FileSize::Gigabytes(size as f64 / 1_000_000_000.0),
    };

    match filesize {
        FileSize::Bytes(bytes) => format!("{} bytes", bytes),
        FileSize::Kilobytes(kb) => format!("{:.2} KB", kb),
        FileSize::Megabytes(mb) => format!("{:.2} MB", mb),
        FileSize::Gigabytes(gb) => format!("{:.2} GB", gb),
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len()<2 {
        println!("No file size");
        return // I don't know why it doesn't just return when I remove the semicolin from the line above
    }
    //println!("Size is: {}", args[1]);

    let filesize: Vec<&str> = args[1].split_whitespace().collect();
    if filesize.len()<2 {
        println!("Make sure to separate the number from the units with a space!");
        return
    }
    let filesize_num: f64 = match filesize[0].parse::<f64>() {
        Ok(num) => num,
        Err(_) => {
            println!("Not a valid number!");
            return
        }
    };
    if filesize_num<0.0 {
        println!("The size has to be positive!");
        return
    }
    let filesize_unit: String = String::from(filesize[1]).to_lowercase();
    //println!("Converted size is: {} {}", filesize_num, filesize_unit);

    let bytes: u64 = match filesize_unit.as_str() {
        "bytes" => filesize_num as u64,
        "kb" => (filesize_num*1_000.0) as u64,
        "mb" => (filesize_num*1_000_000.0) as u64,
        "gb" => (filesize_num*1_000_000_000.0) as u64,
        _ => {
            println!("Not a valid unit!");
            return
        }
    };

    //let result: String = format_size(bytes);
    //println!("{}", result)

    //println!("Bytes is: {}", bytes);

    let filesize: FileSize = FileSize::from_bytes(bytes);
    filesize.debug();
}