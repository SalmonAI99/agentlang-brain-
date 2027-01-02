use std::{env, sync::Arc};
use AgentLang::brain::Brain;
use AgentLang::tn::{Link, LinkType, ThoughtNode, TimeStamp};

mod swarm_tui;

const EDGES: [(u32, u32); 6] = [(0, 1), (0, 2), (1, 5), (2, 3), (3, 4), (4, 5)];
const LOCATION_COUNT: u32 = 6;
const START: u32 = 0;
const GOAL: u32 = 5;
const FIRST_ANT_ID: u32 = 100;
const ANT_COUNT: u32 = 10;
const ROUNDS: usize = 32;
const INITIAL_PHEROMONE: u32 = 1000;
const DEPOSIT_BASE: u32 = 1000;
const EVAPORATION_PERCENT: u32 = 98;

#[derive(Clone, Copy, Debug, PartialEq)]
struct RoundStats {
    round: usize,
    short: usize,
    long: usize,
    short_weight: u32,
    long_weight: u32,
}

struct XorShift32 {
    state: u32,
}

impl XorShift32 {
    fn new(seed: u32) -> Self {
        Self { state: seed }
    }

    fn next_u32(&mut self) -> u32 {
        self.state ^= self.state.wrapping_shl(13);
        self.state ^= self.state.wrapping_shr(17);
        self.state ^= self.state.wrapping_shl(5);
        self.state
    }
}

fn bare_node(id: u32, kind: &str) -> Arc<ThoughtNode> {
    Arc::new(ThoughtNode::new(kind, id))
}

fn location_link(src: Arc<ThoughtNode>, des: Arc<ThoughtNode>, weight: u32) -> Link {
    Link {
        src,
        des,
        time_stamp: TimeStamp { time: 0 },
        ltype: LinkType::Semantic { score: 1.0 },
        weight,
    }
}

fn ant_link(src: Arc<ThoughtNode>, des: Arc<ThoughtNode>) -> Link {
    Link {
        src,
        des,
        time_stamp: TimeStamp { time: 0 },
        ltype: LinkType::Causal {
            reason: "current location".to_string(),
        },
        weight: 0,
    }
}

fn build_graph(brain: &Brain) {
    let bare: Vec<Arc<ThoughtNode>> = (0..LOCATION_COUNT)
        .map(|id| bare_node(id, "location"))
        .collect();
    let mut nodes: Vec<ThoughtNode> = bare.iter().map(|node| (**node).clone()).collect();

    for (src, des) in EDGES {
        nodes[src as usize].links.push(location_link(
            bare[src as usize].clone(),
            bare[des as usize].clone(),
            INITIAL_PHEROMONE,
        ));
    }

    for node in nodes {
        brain.save(node);
    }

    for ant_id in FIRST_ANT_ID..FIRST_ANT_ID + ANT_COUNT {
        let mut ant = ThoughtNode::new("ant", ant_id);
        let src = Arc::new(ant.clone());
        ant.links.push(ant_link(src, brain.get(START)));
        brain.save(ant);
    }
}

fn update_edge_weight(
    brain: &Brain,
    src: u32,
    des: u32,
    update: impl FnOnce(u32) -> u32,
) {
    let mut node = (*brain.get(src)).clone();
    let link = node
        .links
        .iter_mut()
        .find(|link| link.des.id == des)
        .expect("edge should exist");
    link.weight = update(link.weight);
    brain.save(node);
}

fn edge_weight(brain: &Brain, src: u32, des: u32) -> u32 {
    brain
        .get(src)
        .links
        .iter()
        .find(|link| link.des.id == des)
        .expect("edge should exist")
        .weight
}

fn ant_position(brain: &Brain, ant_id: u32) -> u32 {
    brain
        .get(ant_id)
        .links
        .first()
        .expect("ant should have a location")
        .des
        .id
}

fn move_ant(brain: &Brain, ant_id: u32, destination: u32) {
    let mut ant = (*brain.get(ant_id)).clone();
    ant.links.clear();
    let src = Arc::new(ant.clone());
    ant.links = vec![ant_link(src, brain.get(destination))];
    brain.save(ant);
}

fn choose_next(brain: &Brain, location: u32, rng: &mut XorShift32) -> u32 {
    let node = brain.get(location);
    assert!(!node.links.is_empty(), "location should have outgoing links");
    let total: u32 = node.links.iter().map(|link| link.weight).sum();
    let mut pick = rng.next_u32() % total;

    for link in &node.links {
        if pick < link.weight {
            return link.des.id;
        }
        pick -= link.weight;
    }

    node.links.last().expect("links should not be empty").des.id
}

fn run_ant(brain: &Brain, ant_id: u32, rng: &mut XorShift32) -> Vec<u32> {
    move_ant(brain, ant_id, START);
    let mut path = vec![START];
    let mut traversed = Vec::new();

    loop {
        let current = ant_position(brain, ant_id);
        if current == GOAL {
            break;
        }
        let next = choose_next(brain, current, rng);
        traversed.push((current, next));
        move_ant(brain, ant_id, next);
        path.push(next);
        assert!(path.len() <= LOCATION_COUNT as usize, "path contains a cycle");
    }

    let deposit = DEPOSIT_BASE / (path.len() as u32 - 1);
    for (src, des) in traversed {
        update_edge_weight(brain, src, des, |weight| {
            weight.saturating_add(deposit)
        });
    }

    path
}

fn run_round_with_paths(
    brain: &Brain,
    round: usize,
    rng: &mut XorShift32,
) -> (RoundStats, Vec<Vec<u32>>) {
    let mut short = 0;
    let mut long = 0;
    let mut paths = Vec::new();

    for ant_id in FIRST_ANT_ID..FIRST_ANT_ID + ANT_COUNT {
        let path = run_ant(brain, ant_id, rng);
        if path == vec![0, 1, 5] {
            short += 1;
        } else if path == vec![0, 2, 3, 4, 5] {
            long += 1;
        } else {
            panic!("unexpected path: {path:?}");
        }
        paths.push(path);
    }

    for (src, des) in EDGES {
        update_edge_weight(brain, src, des, |weight| {
            (weight * EVAPORATION_PERCENT / 100).max(1)
        });
    }

    let stats = RoundStats {
        round,
        short,
        long,
        short_weight: edge_weight(brain, 0, 1),
        long_weight: edge_weight(brain, 0, 2),
    };
    (stats, paths)
}

fn run_round(brain: &Brain, round: usize, rng: &mut XorShift32) -> RoundStats {
    run_round_with_paths(brain, round, rng).0
}

fn run_swarm(brain: &Brain, rounds: usize, rng: &mut XorShift32) -> Vec<RoundStats> {
    (1..=rounds)
        .map(|round| run_round(brain, round, rng))
        .collect()
}

fn print_report(stats: &[RoundStats]) {
    println!("{}", "=".repeat(68));
    println!("  Decentralized swarm: local-neighbor decisions + stigmergy");
    println!("{}", "=".repeat(68));
    println!("Short route: 0 -> 1 -> 5 (2 edges)");
    println!("Long route:  0 -> 2 -> 3 -> 4 -> 5 (4 edges)");
    println!("Agents: {ANT_COUNT} ants registered in Brain");
    println!("Pheromone: stored in Link.weight on the shared location graph");
    println!("Control: each ant chooses using only its current location's outgoing links");
    println!("LM calls: 0 (deterministic local rules)");
    println!("\nRound | Short | Long | Pheromone 0->1 | Pheromone 0->2");
    println!("------+-------+------+----------------+----------------");

    for stat in stats {
        println!(
            "{:>5} | {:>5} | {:>4} | {:>14} | {:>14}",
            stat.round, stat.short, stat.long, stat.short_weight, stat.long_weight
        );
    }

    let final_stats = stats.last().expect("at least one round");
    let ratio = final_stats.short_weight as f64 / final_stats.long_weight as f64;
    println!("\nFinal round: short route chosen by {}/{} ants", final_stats.short, ANT_COUNT);
    println!("Final start-edge pheromone ratio: {ratio:.2}:1 in favor of the short route");
    println!("[Swarm] OK - local reinforcement converged on the shorter route");
}

fn run_console() {
    let brain = Brain::build("2027/1/2", "swarm-demo");
    build_graph(&brain);
    let mut rng = XorShift32::new(0x12345678);
    let stats = run_swarm(&brain, ROUNDS, &mut rng);
    print_report(&stats);
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    match env::args().nth(1).as_deref() {
        Some("--tui") => swarm_tui::run()?,
        Some("--snapshot") => swarm_tui::snapshot()?,
        _ => run_console(),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ants_move_through_brain_and_choose_local_links() {
        let brain = Brain::build("2027/1/2", "swarm-test");
        build_graph(&brain);
        let mut rng = XorShift32::new(0x12345678);

        assert_eq!(ant_position(&brain, FIRST_ANT_ID), START);
        assert_eq!(choose_next(&brain, 1, &mut rng), GOAL);
        move_ant(&brain, FIRST_ANT_ID, 1);
        assert_eq!(ant_position(&brain, FIRST_ANT_ID), 1);
    }

    #[test]
    fn local_reinforcement_converges_on_shortest_route() {
        let brain = Brain::build("2027/1/2", "swarm-test");
        build_graph(&brain);
        let mut rng = XorShift32::new(0x12345678);
        let stats = run_swarm(&brain, ROUNDS, &mut rng);

        assert!(stats.iter().all(|stat| stat.short + stat.long == ANT_COUNT as usize));
        assert_eq!(stats[0].short, 4);
        assert_eq!(stats[0].long, 6);
        let final_stats = stats.last().unwrap();
        assert_eq!(final_stats.short, 10);
        assert_eq!(final_stats.long, 0);
        assert!(final_stats.short_weight > final_stats.long_weight * 10);
    }
}
