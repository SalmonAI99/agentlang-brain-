use std::env;
use std::fs;
use std::collections::HashMap;

pub fn cat() -> String {

    let file_path = "./text/poem.txt";
    println!("In file {file_path}");

    let contents = fs::read_to_string(file_path)
        .expect("Should have been able to read the file");

    println!("With text:\n{contents}");
    contents
}

fn file_index(entry: &fs::DirEntry, ihm: HashMap<String, u32>) -> HashMap<String, u32> {
    let contents = fs::read_to_string(entry.path())
                        .expect("Should have been able to read the file");
                        // Here, `entry` is a `DirEntry`.
    //index this file
    let ihm: HashMap<String, u32> = contents.as_str().split(|x: char| x.is_whitespace())
                                        .filter(|x| *x != "")
                                        .fold(ihm, |ihm, x| {
                                            let mut ihm = ihm.clone();
                                            if let Some(cnt) = ihm.get(x) {
                                                ihm.insert(x.to_string(), cnt+1);
                                                ihm
                                            } else {
                                                ihm.insert(x.to_string(), 1);
                                                ihm
                                            }
                                        });
    
    ihm.clone()

}

fn main() {
    //read dir
    let dir_name = "./src";
    for entry in fs::read_dir(dir_name).unwrap() {
        let entry = entry.unwrap();
        if let Ok(metadata) = entry.metadata() {
            // Now let's show our entry's permissions!
            println!("{:?}: {:?} : {:?}", entry.path(), metadata.permissions(), metadata.modified());
                if metadata.file_type().is_file() {
                    let ihm = file_index(&entry, HashMap::new());
                    println!("ihm: {:?}", ihm);
                }
        } else {
            println!("Couldn't get metadata for {:?}", entry.path());
        }

    }
}

#[cfg(test)]
mod test {
    #[test] 
    fn hello() {
        println!("test")
    }
}