use std::env;
use std::fs;
use std::collections::{HashMap, BTreeSet};
use std::cmp::Ordering;
use std::path::PathBuf;
#[derive(Eq, PartialEq, Clone, Debug)]
struct TokenCnt {
    word: String, 
    occurence_cnt: u32
}
#[derive(Debug)]
struct Doc {
    tf: TermFreq, // word -> word count
    tset: BTreeSet<TokenCnt>, // priority queue for the Token
    wc: u32, // word count of any word
}
type DocFreq = HashMap<String, u32>; //term frequency in all the document ('a' in doc / 'a' in docs)
type TermFreq = HashMap<String, u32>; //term frequency in a file ('a' in doc / any_str in doc)
type Docs = HashMap<PathBuf, Doc>; //filename -> Doc


pub struct Index {
    pub docs: Docs,
    pub df: DocFreq,
}

impl PartialOrd for TokenCnt {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for TokenCnt {
    fn cmp(&self, other: &Self) -> Ordering {
        self.occurence_cnt
            .cmp(&other.occurence_cnt)
    }
}

// struct TokenMaps {
//     ihm: HashMap<String, u32>,
// }
pub fn cat() -> String {

    let file_path = "./text/poem.txt";
    println!("In file {file_path}");

    let contents = fs::read_to_string(file_path)
        .expect("Should have been able to read the file");

    println!("With text:\n{contents}");
    contents
}

fn file_index(entry: &fs::DirEntry, index: &mut Index)  {
    let contents = fs::read_to_string(entry.path())
                        .expect("Should have been able to read the file");
                        // Here, `entry` is a `DirEntry`.
    //index this file
    let doc 
                    = contents.as_str().split(|x: char| x.is_whitespace())
                                        .filter(|x| *x != "")
                                        .fold(Doc {tf: HashMap::new(), tset: BTreeSet::new(), wc: 0}, |doc, x| {
                                            let mut ihm = doc.tf.clone();
                                            let mut tset = doc.tset.clone();
                                            if let Some(cnt) = doc.tf.get(x) {
                                                ihm.insert(x.to_string(), cnt.clone()+1);
                                                tset.remove(&TokenCnt{word: x.to_string(), occurence_cnt: cnt.clone()});
                                                tset.insert(TokenCnt{word: x.to_string(), occurence_cnt: cnt+1});
                                                Doc {tf: ihm, tset: tset, wc: doc.wc + 1}
                                            } else {
                                                ihm.insert(x.to_string(), 1);
                                                tset.insert(TokenCnt{word: x.to_string(), occurence_cnt: 0});
                                                Doc {tf: ihm, tset: tset, wc: doc.wc + 1}
                                            }
                                        });
    
    index.docs.insert(entry.path(), doc);

}
fn query(str: &str) {todo!("query the index")}

fn main() {
    //read dir
    let dir_name = "./src";
    let mut index = Index {docs: HashMap::new(), df: HashMap::new()};
    for entry in fs::read_dir(dir_name).unwrap() {
        let entry = entry.unwrap();
        if let Ok(metadata) = entry.metadata() {
            // Now let's show our entry's permissions!
            println!("{:?}: {:?} : {:?}", entry.path(), metadata.permissions(), metadata.modified());
                if metadata.file_type().is_file() {
                    let _ = file_index(&entry, &mut index);
                }
        } else {
            println!("Couldn't get metadata for {:?}", entry.path());
        }

    }

    println!("Index: {:?}", index.docs);
}

#[cfg(test)]
mod test {
    #[test] 
    fn hello() {
        println!("test")
    }
}