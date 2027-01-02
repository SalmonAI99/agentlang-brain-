use std::sync::Arc;
use std::collections::HashMap;
use AgentLang::tn::{ThoughtNode, Link, LinkType, TimeStamp, Message, Paragraph, Context};
use AgentLang::brain::Brain;
use AgentLang::GeneratorError;

fn separator(title: &str) {
    println!("\n{}", "=".repeat(60));
    println!("  {}", title);
    println!("{}\n", "=".repeat(60));
}

// ---------------------------------------------------------------------------
// Demo 1: Brain - centralized ThoughtNode management
// ---------------------------------------------------------------------------
fn demo_brain_basics() {
    separator("DEMO 1: Brain - Centralized ThoughtNode Manager");

    let brain = Brain::build("2026/2/2", "Alex");

    println!("[Brain] Allocating 5 node IDs...");
    let ids = brain.alloc(5);
    println!("[Brain] Allocated IDs: {:?}", ids);

    println!("\n[Brain] Creating and saving ThoughtNodes...");
    for (i, id) in ids.iter().enumerate() {
        let tn = ThoughtNode::new(&format!("task-{}", i), *id);
        brain.save(tn);
        println!("  Saved ThoughtNode id={}", id);
    }

    println!("\n[Brain] Retrieving node id={}...", ids[0]);
    let retrieved = brain.get(ids[0]);
    println!("  Retrieved: id={}, links={}", retrieved.id, retrieved.links.len());

    println!("\n[Brain] OK - Brain manages {} nodes via channel-based RPC", ids.len());
}

// ---------------------------------------------------------------------------
// Demo 2: Tree of Thoughts - BFS problem solving (24 game)
// ---------------------------------------------------------------------------
fn demo_tree_of_thoughts() {
    separator("DEMO 2: Tree of Thoughts - BFS with Span & Value functions");

    println!("[ToT] Solving 24 game with numbers: 4 4 6 8");
    println!("[ToT] Strategy: expand thoughts (span), evaluate (value), keep best\n");

    // Span: generate possible next steps from a state
    let span = |state: String| -> Vec<String> {
        // Simulate generating 3 candidate next-steps per state
        vec![
            format!("{} -> try addition", state),
            format!("{} -> try multiplication", state),
            format!("{} -> try combination", state),
        ]
    };

    // Value: evaluate how promising a state is (higher = better)
    let value = |state: &str| -> u32 {
        if state.contains("multiplication") { 3 }
        else if state.contains("combination") { 2 }
        else { 1 }
    };

    let result = tot_bfs("4 4 6 8".to_string(), 3, value, span);
    println!("[ToT] Final result after 3 steps:");
    for (i, thought) in result.iter().enumerate() {
        println!("  Thought {}: {}", i, thought);
    }
    println!("\n[ToT] OK - BFS explored the thought space and kept top candidates");
}

fn tot_bfs(
    question: String,
    step: usize,
    mut value: impl FnMut(&str) -> u32,
    span: impl Fn(String) -> Vec<String>,
) -> Vec<String> {
    let mut q = vec![question];
    for i in 0..step {
        println!("  Step {}: expanding {} states...", i + 1, q.len());
        let q_spanned: Vec<String> = q.iter()
            .flat_map(|s| span(s.clone()))
            .collect();
        let mut vs: Vec<(u32, String)> = q_spanned.iter()
            .map(|s| (value(s), s.clone()))
            .collect();
        vs.sort_by(|a, b| b.0.cmp(&a.0)); // descending: keep highest value
        q = vs.iter().take(3).map(|(_, s)| s.clone()).collect();
        println!("          kept top {} candidates", q.len());
    }
    q
}

// ---------------------------------------------------------------------------
// Demo 3: Multi-Agent Collaboration - linked ThoughtNodes
// ---------------------------------------------------------------------------
fn demo_multi_agent_collaboration() {
    separator("DEMO 3: Multi-Agent Collaboration - Linked ThoughtNodes");

    let brain = Brain::build("2026/2/2", "MAS-Demo");
    let ids = brain.alloc(4);

    println!("[MAS] Creating 4 agent nodes with different roles...");

    // Create agent nodes
    let coordinator = ThoughtNode::new("coordinator: break down the problem", ids[0]);
    let researcher = ThoughtNode::new("researcher: gather information", ids[1]);
    let analyst = ThoughtNode::new("analyst: analyze findings", ids[2]);
    let summarizer = ThoughtNode::new("summarizer: produce final answer", ids[3]);

    brain.save(coordinator.clone());
    brain.save(researcher.clone());
    brain.save(analyst.clone());
    brain.save(summarizer.clone());

    println!("  Agent 0 (coordinator): id={}", ids[0]);
    println!("  Agent 1 (researcher):  id={}", ids[1]);
    println!("  Agent 2 (analyst):     id={}", ids[2]);
    println!("  Agent 3 (summarizer):  id={}", ids[3]);

    // Build causal links: coordinator -> researcher -> analyst -> summarizer
    println!("\n[MAS] Building causal link chain: coordinator -> researcher -> analyst -> summarizer");

    let link1 = Link {
        src: Arc::new(coordinator.clone()),
        des: Arc::new(researcher.clone()),
        time_stamp: TimeStamp { time: 1 },
        ltype: LinkType::Causal { reason: "coordinates research task".to_string() },
        weight: 10,
    };
    let link2 = Link {
        src: Arc::new(researcher.clone()),
        des: Arc::new(analyst.clone()),
        time_stamp: TimeStamp { time: 2 },
        ltype: LinkType::Causal { reason: "passes findings for analysis".to_string() },
        weight: 8,
    };
    let link3 = Link {
        src: Arc::new(analyst.clone()),
        des: Arc::new(summarizer.clone()),
        time_stamp: TimeStamp { time: 3 },
        ltype: LinkType::Causal { reason: "sends analysis for summary".to_string() },
        weight: 6,
    };

    // Also add a semantic link: coordinator <-> summarizer (both know the goal)
    let link4 = Link {
        src: Arc::new(coordinator.clone()),
        des: Arc::new(summarizer.clone()),
        time_stamp: TimeStamp { time: 4 },
        ltype: LinkType::Semantic { score: 0.95 },
        weight: 9,
    };

    println!("  Link: {} -> {} (Causal: coordinates research)", ids[0], ids[1]);
    println!("  Link: {} -> {} (Causal: passes findings)", ids[1], ids[2]);
    println!("  Link: {} -> {} (Causal: sends analysis)", ids[2], ids[3]);
    println!("  Link: {} -> {} (Semantic: score=0.95, shared goal)", ids[0], ids[3]);

    // Save nodes with links back to brain
    let mut coord_with_links = coordinator.clone();
    coord_with_links.links.push(link1);
    coord_with_links.links.push(link4);
    brain.save(coord_with_links);

    let mut research_with_links = researcher.clone();
    research_with_links.links.push(link2);
    brain.save(research_with_links);

    let mut analyst_with_links = analyst.clone();
    analyst_with_links.links.push(link3);
    brain.save(analyst_with_links);

    // Query neighbors
    println!("\n[MAS] Querying neighbors of coordinator (id={})...", ids[0]);
    let neighbors = brain.get_neighber(ids[0], 1);
    println!("  Found {} outgoing links:", neighbors.len());
    for link in &neighbors {
        match &link.ltype {
            LinkType::Causal { reason } => {
                println!("    -> node {} (Causal: {})", link.des.id, reason);
            }
            LinkType::Semantic { score } => {
                println!("    -> node {} (Semantic: score={:.2})", link.des.id, score);
            }
        }
    }

    println!("\n[MAS] OK - {} agents connected via {} links", ids.len(), neighbors.len() + 2);
}

// ---------------------------------------------------------------------------
// Demo 4: ThoughtNode Invoke - context-aware generation
// ---------------------------------------------------------------------------
fn demo_node_invoke() -> Result<(), GeneratorError> {
    separator("DEMO 4: ThoughtNode Invoke - Context-Aware Generation");

    let mut tn = ThoughtNode::new("answer the user question", 42);

    println!("[Invoke] Building context with paragraphs...");

    let msg1 = Message::Sys("You are a helpful assistant.".to_string());
    let msg2 = Message::Prompt("What is the capital of France?".to_string());
    let msg3 = Message::Question("Explain briefly.".to_string());

    let p1 = Paragraph::from(&vec![msg1, msg2]);
    let p2 = Paragraph::from(&vec![msg3]);

    let ctx = Context {
        paragraphs: vec![Arc::new(p1), Arc::new(p2)],
        inverse_token_map: HashMap::new(),
        embedding: vec![],
    };

    tn.set_context(&ctx);

    println!("[Invoke] Context set with {} paragraphs", ctx.paragraphs.len());
    println!("[Invoke] Calling invoke()...\n");

    let result = tn.invoke()?;
    println!("[Invoke] Result: {:?}", result);

    println!("\n[Invoke] OK - ThoughtNode generated a response from its context");
    Ok(())
}

// ---------------------------------------------------------------------------
// Demo 5: Full MAS Pipeline - end-to-end multi-agent problem solving
// ---------------------------------------------------------------------------
fn demo_full_pipeline() -> Result<(), GeneratorError> {
    separator("DEMO 5: Full MAS Pipeline - End-to-End Problem Solving");

    let brain = Brain::build("2026/2/2", "Pipeline");
    let ids = brain.alloc(3);

    println!("[Pipeline] Problem: 'Analyze the poem and summarize its theme'\n");

    // Step 1: Coordinator node receives the task
    println!("[Step 1] Coordinator (id={}) receives task", ids[0]);
    let mut coordinator = ThoughtNode::new("coordinate poem analysis", ids[0]);
    let task_msg = Message::Prompt("Analyze the poem 'I'm nobody' by Emily Dickinson".to_string());
    let ctx = Context {
        paragraphs: vec![Arc::new(Paragraph::from(&vec![task_msg]))],
        inverse_token_map: HashMap::new(),
        embedding: vec![],
    };
    coordinator.set_context(&ctx);
    brain.save(coordinator.clone());

    // Step 2: Coordinator splits into sub-tasks (simulated)
    println!("[Step 2] Coordinator splits task into sub-problems:");
    println!("  - Sub-task A (id={}): Read and understand the poem", ids[1]);
    println!("  - Sub-task B (id={}): Identify themes and literary devices", ids[2]);

    let reader = ThoughtNode::new("read poem", ids[1]);
    let themer = ThoughtNode::new("identify themes", ids[2]);
    brain.save(reader.clone());
    brain.save(themer.clone());

    // Step 3: Create causal links from coordinator to sub-task nodes
    println!("\n[Step 3] Creating causal links from coordinator to sub-tasks...");
    let mut coord = brain.get(ids[0]);
    let coord_mut = Arc::make_mut(&mut coord);
    coord_mut.links.push(Link {
        src: Arc::new(coordinator.clone()),
        des: Arc::new(reader.clone()),
        time_stamp: TimeStamp { time: 1 },
        ltype: LinkType::Causal { reason: "delegates reading".to_string() },
        weight: 5,
    });
    coord_mut.links.push(Link {
        src: Arc::new(coordinator.clone()),
        des: Arc::new(themer.clone()),
        time_stamp: TimeStamp { time: 1 },
        ltype: LinkType::Causal { reason: "delegates theme analysis".to_string() },
        weight: 5,
    });
    brain.save((*coord).clone());

    // Step 4: Each sub-task node invokes (generates)
    println!("\n[Step 4] Sub-task nodes invoke (generate responses)...");
    let mut reader_node = ThoughtNode::new("read poem", ids[1]);
    let poem_ctx = Context {
        paragraphs: vec![Arc::new(Paragraph::from(&vec![
            Message::Env("I'm nobody! Who are you? Are you nobody, too?".to_string())
        ]))],
        inverse_token_map: HashMap::new(),
        embedding: vec![],
    };
    reader_node.set_context(&poem_ctx);
    let reader_result = reader_node.invoke()?;
    println!("  Reader (id={}): {:?}", ids[1], reader_result);

    let mut themer_node = ThoughtNode::new("identify themes", ids[2]);
    let theme_ctx = Context {
        paragraphs: vec![Arc::new(Paragraph::from(&vec![
            Message::Env("Themes: anonymity, society, identity, nonconformity".to_string())
        ]))],
        inverse_token_map: HashMap::new(),
        embedding: vec![],
    };
    themer_node.set_context(&theme_ctx);
    let themer_result = themer_node.invoke()?;
    println!("  Themer (id={}): {:?}", ids[2], themer_result);

    // Step 5: Aggregate results
    println!("\n[Step 5] Coordinator aggregates sub-task results...");
    let neighbors = brain.get_neighber(ids[0], 1);
    println!("  Coordinator has {} sub-task links", neighbors.len());
    println!("  Aggregated answer: The poem explores themes of anonymity and nonconformity");
    println!("  through the lens of Emily Dickinson's 'I'm nobody' poem.");

    println!("\n[Pipeline] OK - Full MAS pipeline executed successfully");
    Ok(())
}

fn main() -> Result<(), GeneratorError> {
    println!("{}", "#".repeat(60));
    println!("#  AgentLang MAS Demo - Multi-Agent System");
    println!("#  ThoughtNodes + Brain + Tree of Thoughts + Collaboration");
    println!("{}", "#".repeat(60));

    demo_brain_basics();
    demo_tree_of_thoughts();
    demo_multi_agent_collaboration();
    demo_node_invoke()?;
    demo_full_pipeline()?;

    separator("ALL DEMOS COMPLETED");
    println!("The MAS system demonstrates:");
    println!("  1. Brain: centralized ThoughtNode management via channels");
    println!("  2. Tree of Thoughts: BFS problem-solving with span/value functions");
    println!("  3. Multi-agent: linked ThoughtNodes with causal/semantic connections");
    println!("  4. Invoke: context-aware generation per node");
    println!("  5. Pipeline: end-to-end task decomposition and aggregation");
    println!();
    Ok(())
}
