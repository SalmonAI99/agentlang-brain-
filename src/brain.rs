use std::sync::{mpsc, Arc};
use std::thread;
use std::collections::HashMap;
// use crate::tn::{Link, ThoughtNode};
use crate::tn::Link;
use crate::tn::ThoughtNode;
// use crate::tn::TimeStamp;


// centralized manager of thoughtnodes.
// channel as command input.
pub struct Brain {
    time_stamp: String,
    owner: String,
    ch_tx: mpsc::Sender<BrainChannelMSG>
}
struct BrainImpl {
    new_node_id: u32,
    nodes: HashMap<u32, Arc<ThoughtNode>>
}
 
enum BrainChannelMSG {
    BrainCellCreateMSG { id: u32, tn: Arc<ThoughtNode> },
    BrainCellGetMSG { id: u32, tx: mpsc::Sender<Arc<ThoughtNode>> },
    BrainCellAllocMSG { num: u32, tx: mpsc::Sender<Vec<u32>> },
    BrainCellNeighber {id: u32, hop: u32, tx: mpsc::Sender<Vec<Link>>}
}

impl Brain {
    // go like channel for central brain
    pub fn build(time_stamp: &str, owner: &str) -> Self {

        println!("brain build called");
        let (tx, rx) = mpsc::channel::<BrainChannelMSG>();
        let mut brain_impl = BrainImpl {new_node_id: 0, nodes: HashMap::new()};
        thread::spawn(move || {
            loop{
                let msg = match rx.recv() {
                    Ok(m) => m,
                    Err(_) => break,
                };
                match msg {
                    BrainChannelMSG::BrainCellCreateMSG {id, tn} => {
                        brain_impl.nodes.insert(id, tn);
                    },
                    BrainChannelMSG::BrainCellGetMSG {id, tx} => {
                        let _ = tx.send(brain_impl.nodes.get(&id).expect("should have this").clone()).unwrap();
                    }
                    BrainChannelMSG::BrainCellAllocMSG {num, tx} => {
                        let mut ids = vec!();
                        for i in brain_impl.new_node_id..brain_impl.new_node_id+num {
                            ids.push(i);
                        }
                        let _ = tx.send(ids);
                        brain_impl.new_node_id += num;
                    },
                    BrainChannelMSG::BrainCellNeighber {id, hop, tx} => {
                        //get the nb within hop hop
                        assert!(hop == 1, "hop is not 1: {}", hop);
                        let _ = tx.send(brain_impl.nodes.get(&id).unwrap().links.clone());
                    }
                }
            }
        });
        Self {
            time_stamp: time_stamp.to_owned(),
            owner: owner.to_owned(),
            ch_tx: tx
        }
    }
    pub fn save(&self, tn: ThoughtNode) {
        self.ch_tx.send(BrainChannelMSG::BrainCellCreateMSG {id: tn.id, tn: Arc::new(tn)}).unwrap();
    }

    pub fn get(&self, id: u32) -> Arc<ThoughtNode> {
        let (tx_tn, rx_tn) = mpsc::channel::<Arc<ThoughtNode>>();
        self.ch_tx.send(BrainChannelMSG::BrainCellGetMSG {id: id, tx: tx_tn}).unwrap();
        rx_tn.recv().unwrap()
    }
    pub fn alloc(&self, num: u32) -> Vec<u32> {
        let (tx, rx) = mpsc::channel::<Vec<u32>>();
        self.ch_tx.send(BrainChannelMSG::BrainCellAllocMSG {num, tx}).unwrap();
        rx.recv().unwrap()
    }
    pub fn get_neighber(&self, id: u32, hop: u32) -> Vec<Link> {
        let (tx, rx) = mpsc::channel::<Vec<Link>>();
        self.ch_tx.send(BrainChannelMSG::BrainCellNeighber {id, hop, tx}).unwrap();
        rx.recv().unwrap()
    }
}

