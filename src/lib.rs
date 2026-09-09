pub mod myfs;
pub mod brain;
pub mod tn;

#[derive(Debug, Clone)]
pub struct Generator{
    model: String,
}

impl Generator {
    pub fn new() -> Self {
        Self {model: "[model]".to_string()}
    }
    fn generate(&self, prompt: &str) -> &str{
        let res =  "Generation result for ";
        println!("generate_log: {} -> {}",  prompt.to_owned(), res);
        res
    }
}


#[cfg(test)]
mod test{
    use crate::tn::{Context, Link, LinkType, Message, Neuron, Paragraph, ThoughtNode, TimeStamp};
    use std::{collections::HashMap, sync::Arc};
    use crate::brain::Brain;
    #[test]
    fn tn_invoke(){
        let mut tn = ThoughtNode::new("question", 9);
        let msg = Message::Prompt("test".to_string());
        let p = Paragraph::from(&vec!(msg.clone(), msg));
        let prgfs = vec![Arc::new(p.clone()), Arc::new(p)];
        let ctx = Context {
            paragraphs: prgfs,
            inverse_token_map: HashMap::new(),
            embedding: vec![]
        };
        tn.set_context(&ctx);
        let invk_str = format!("{:?}", tn.invoke());
        assert_eq!(invk_str, "Generation result for ".to_string());
    }
    fn brain_build(){
        let b = Brain::build("2026/2/2", "Alex");
        let tn = ThoughtNode::new("question", 9);
        b.save(tn.clone());
        let tn_got = b.get(tn.id);
        assert_eq!(tn_got.id, tn.id);
    }
    #[test]
    fn brain_alloc(){
        let b = Brain::build("2026/2/2", "Alex");
        let ids = b.alloc(10);
        println!("{:?}", ids);
        assert_eq!(ids.len(), 10);
    }
    // #[test]
    // fn test_brain_get_neighber() {
    //     let b = Brain::build("2026/2/2", "Alex");
    //     let mut tn = ThoughtNode::new("question", 9);
    //     let tn2 = ThoughtNode::new("question", 10);
    //     tn.links.push(Link {
    //         src: Arc::new(tn.clone()),
    //         des: Arc::new(tn2.clone()),
    //         time_stamp: TimeStamp {time: 0},
    //         // weight: f32,
    //         ltype: LinkType::Causal{reason: "".to_string()}
    //     });
    //     b.save(tn.clone());
    //     b.save(tn2.clone());
    //     let links = b.get_neighber(tn.id, 1);
    //     assert_eq!(links.len(), 1);
    //     assert_eq!(links[0].src.id, 9);
    // }
}
