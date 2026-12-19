//! `ENGINE-UNIVERSAL-SERVICES.154`: a measure over the tree a grammar returns.
//!
//! Some languages bound the SIZE of what a construct can stand for, and the size goes through references that may
//! point anywhere in the text: PCRE2 refuses a lookbehind whose text has no longest length, also where the length is
//! that of a group called by its number. No rule can say it, and no question to the fact store can: it is a value
//! computed over the finished tree.
//!
//! A grammar declares the measure as a table (`@tree_measure:`). Each row names the nodes it fits by the values of
//! their fields, the first row that fits counts, and it says how long such a node is: a fixed interval, no limit, the
//! count of a list, the sum of some fields, the widest of some alternatives, a repetition, or the length of the node
//! that a reference names. A row can set a node `apart` (it adds nothing to what it stands in) and can demand that it
//! stays `bounded`. A rule asks with `@predicate: { name: tree_measure_holds, args: [NAME], phase: final }`; a text in
//! which no rule asks pays nothing.
//!
//! The evaluator keeps its own stack: a chain of references is as long as the text allows, and it must not be the
//! stack of the thread that parses.

use super::pgen_value::PgenValue;
use super::unified_semantic_ast::UnifiedSemanticValue;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A field of a node, reached from it: `quantifier.min` is `["quantifier", "min"]`.
pub type FieldPath = Vec<String>;

/// One `@tree_measure:` table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TreeMeasure {
    pub name: String,
    /// The field of the returned root where the measured alternatives stand; the root itself where it has no such
    /// field (a parse from another start rule).
    pub at: FieldPath,
    /// The length of a node that no row fits, and of a text in the place of a node.
    pub otherwise: u64,
    /// A bounded node may be no longer than this, and neither may any sequence read on the way.
    pub longest: u64,
    /// A bounded node may be no longer than this where one of its alternatives has more than one length. Alternatives
    /// that each have one length, be they different, do not make it vary.
    pub longest_if_varies: u64,
    /// How many alternatives one reading of a tree may look at.
    pub alternatives_read: u64,
    /// The fact kind whose facts number the nodes a reference can name, in the order of the text.
    pub number_kind: Option<String>,
    /// The fact kind recorded for a node that a `target` row fits and that has no number.
    pub unnumbered_kind: Option<String>,
    /// How the language writes that a reference counts from where it stands: the sign of one that counts back, and of
    /// one that counts ahead.
    pub signs: Option<(String, String)>,
    pub rows: Vec<TreeMeasureRow>,
}

/// What one `@tree_measure:` directive declares: a table, or rows that stand before those of another table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum DeclaredMeasure {
    Whole(TreeMeasure),
    Like { name: String, like: String, rows: Vec<TreeMeasureRow> },
}

impl DeclaredMeasure {
    pub(crate) fn name(&self) -> &str {
        match self {
            DeclaredMeasure::Whole(TreeMeasure { name, .. }) | DeclaredMeasure::Like { name, .. } => name,
        }
    }

    /// The table. `declared` are all the directives of the grammar; one that stands `like` another names a whole one, so
    /// no chain has to be followed and none can close.
    pub(crate) fn table(&self, declared: &[DeclaredMeasure]) -> Result<TreeMeasure, String> {
        let (name, like, rows) = match self {
            DeclaredMeasure::Whole(measure) => return Ok(measure.clone()),
            DeclaredMeasure::Like { name, like, rows } => (name, like, rows),
        };
        let base = declared
            .iter()
            .find_map(|other| match other {
                DeclaredMeasure::Whole(measure) if measure.name == *like => Some(measure),
                _ => None,
            })
            .ok_or_else(|| format!("`{name}` is like `{like}`, and no table of its own has that name"))?;
        let rows = rows.iter().chain(&base.rows).cloned().collect();
        Payload::checked(TreeMeasure { name: name.clone(), rows, ..base.clone() })
    }
}

/// One row: which nodes it fits, how long they are, and what else they are.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TreeMeasureRow {
    /// Every field named here has one of the texts given for it.
    pub when: Vec<(FieldPath, Vec<String>)>,
    pub size: TreeMeasureSize,
    pub apart: TreeMeasureApart,
    /// A reference can name this node.
    pub target: bool,
    /// The field that holds the name of this target.
    pub named: Option<FieldPath>,
    /// Each alternative of this node numbers its targets from the same number.
    pub renumbers: bool,
    /// Fields that hold further nodes and add no length, in the order of the text.
    pub within: Vec<FieldPath>,
}

/// How long a node is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TreeMeasureSize {
    Between(u64, u64),
    Unlimited,
    /// The rest of the sequence this node stands in counts no more. A node with a repetition stands in a sequence of its
    /// own: it has no length and ends nothing outside its repetition.
    Ends,
    /// The number of elements of a list.
    Count(FieldPath),
    /// The fields one after the other.
    Items(Vec<FieldPath>),
    /// The value of a rule `item (separator item)*`.
    Alternatives(FieldPath),
    /// One alternative per entry, each the fields one after the other. An entry after the first whose fields are all
    /// empty is not there.
    Branches(Vec<Vec<FieldPath>>),
    /// A node, `least` to `most` times; once where both fields are missing, with no limit where `most` is null.
    Repeat { of: FieldPath, least: FieldPath, most: FieldPath },
    /// The target with a number, or the one that many targets before or after this place, as its sign says ([`TreeMeasure::signs`]).
    Number { number: FieldPath, sign: Option<FieldPath>, one_target: bool },
    /// The first target with a name.
    Name { name: FieldPath, one_target: bool },
}

/// Whether a node adds its length to what it stands in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TreeMeasureApart {
    No,
    /// It adds nothing, and nothing limits its own length.
    Free,
    /// It adds nothing, and its own length has to stay within the bounds.
    Bounded,
}

/// Which bound a node breaks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TreeMeasureFinding {
    NoLimit,
    TooLong,
    VariesTooFar,
    TooManyAlternatives,
}

impl TreeMeasureFinding {
    pub fn text(self) -> &'static str {
        match self {
            TreeMeasureFinding::NoLimit => "its length has no limit",
            TreeMeasureFinding::TooLong => "it is too long",
            TreeMeasureFinding::VariesTooFar => "its length varies and can be too long",
            TreeMeasureFinding::TooManyAlternatives => "too many alternatives have to be read to know its length",
        }
    }
}

/// What a reading of a tree says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TreeMeasureVerdict {
    Holds,
    /// `bounded` is the place of the node among the bounded ones, in the order of the text.
    Broken { bounded: usize, finding: TreeMeasureFinding },
    /// The table does not describe this tree: a defect of the grammar, said in words, never an answer about the text.
    DoesNotFit(String),
}

type NodeId = usize;

/// A node to measure and how often it stands there.
#[derive(Debug, Clone, Copy)]
struct Item {
    node: NodeId,
    /// `None` as the second: no limit.
    times: Option<(u64, Option<u64>)>,
}

#[derive(Debug)]
enum Size {
    Between(u64, u64),
    Unlimited,
    Ends,
    Sum(Vec<Item>),
    Widest(Vec<Vec<Item>>),
    Refers(Reference),
}

#[derive(Debug)]
struct Reference {
    to: ReferenceTo,
    one_target: bool,
    /// The innermost target this reference stands in.
    stands_in: Option<usize>,
}

#[derive(Debug)]
enum ReferenceTo {
    Number(Option<u64>),
    Name(String),
}

#[derive(Debug)]
struct Node {
    size: Size,
    apart: TreeMeasureApart,
    /// The target this node is, an index into `Tree::targets`.
    target: Option<usize>,
    /// Of a `Bounded` node: its place among them, in the order of the text.
    bounded: usize,
    /// Of a `Free` node: the bounded nodes in it that stand in no other bounded one.
    holds: Vec<Item>,
}

#[derive(Debug)]
struct Target {
    node: NodeId,
    number: Option<u64>,
    stands_in: Option<usize>,
}

/// The tree as the table sees it.
struct Tree<'m> {
    measure: &'m TreeMeasure,
    /// For each target in the order of the text: does it have a number.
    numbered: &'m [bool],
    nodes: Vec<Node>,
    targets: Vec<Target>,
    by_number: HashMap<u64, usize>,
    by_name: HashMap<String, Vec<usize>>,
    /// The number the last numbered target has.
    number: u64,
    renumbered: bool,
    bounded: usize,
    /// The bounded nodes found so far, one list per enclosing node that keeps one.
    holding: Vec<Vec<Item>>,
    inside: Option<usize>,
}

type Fit<T> = Result<T, String>;

fn field<'v, 'i>(value: &'v PgenValue<'i>, path: &[String]) -> Option<&'v PgenValue<'i>> {
    path.iter().try_fold(value, |value, name| match value {
        PgenValue::Object(pairs) => pairs.iter().find(|(key, _)| key == name).map(|(_, value)| value),
        _ => None,
    })
}

/// The text of a value: a scalar as it is written, a list as its elements one after the other.
fn text_of(value: &PgenValue<'_>, into: &mut String) -> bool {
    match value {
        PgenValue::Str(text) => into.push_str(text),
        PgenValue::Int(number) => into.push_str(&number.to_string()),
        PgenValue::UInt(number) => into.push_str(&number.to_string()),
        PgenValue::Bool(value) => into.push_str(if *value { "true" } else { "false" }),
        PgenValue::Array(items) => return items.iter().all(|item| text_of(item, into)),
        PgenValue::Null | PgenValue::Float(_) | PgenValue::Object(_) => return false,
    }
    true
}

fn text_at(value: &PgenValue<'_>, path: &[String]) -> Option<String> {
    let mut text = String::new();
    text_of(field(value, path)?, &mut text).then_some(text)
}

fn is_empty(value: Option<&PgenValue<'_>>) -> bool {
    matches!(value, None | Some(PgenValue::Null) | Some(PgenValue::Array([])))
}

impl TreeMeasureRow {
    fn fits(&self, value: &PgenValue<'_>) -> bool {
        self.when.iter().all(|(path, texts)| match field(value, path) {
            Some(PgenValue::Str(text)) => texts.iter().any(|wanted| wanted == text),
            Some(_) => text_at(value, path).is_some_and(|text| texts.contains(&text)),
            None => false,
        })
    }
}

impl<'m> Tree<'m> {
    fn push(&mut self, size: Size) -> NodeId {
        self.nodes.push(Node { size, apart: TreeMeasureApart::No, target: None, bounded: 0, holds: Vec::new() });
        self.nodes.len() - 1
    }

    /// The nodes of a value in the place of a sequence: those of a list one after the other, whatever the nesting. A
    /// text in a list is the spelling of something between two nodes.
    fn sequence(&mut self, value: &PgenValue<'_>, items: &mut Vec<Item>) -> Fit<()> {
        match value {
            PgenValue::Array(values) => {
                for value in *values {
                    self.sequence(value, items)?;
                }
                Ok(())
            }
            PgenValue::Object(_) => {
                let item = self.item(value)?;
                items.push(item);
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn fields(&mut self, value: &PgenValue<'_>, paths: &[FieldPath]) -> Fit<Vec<Item>> {
        let mut items = Vec::new();
        for path in paths {
            if let Some(value) = field(value, path) {
                self.sequence(value, &mut items)?;
            }
        }
        Ok(items)
    }

    /// The alternatives of `item (separator item)*`, whose value is `[item, [[separator, item], …]]`. An optional
    /// rule of that shape is `[]` where it is absent and a list of one where it is there.
    fn alternatives(&mut self, value: Option<&PgenValue<'_>>, renumbers: bool) -> Fit<Vec<Vec<Item>>> {
        let mut parts: &[PgenValue<'_>] = match value {
            None | Some(PgenValue::Null) => &[],
            Some(PgenValue::Array(parts)) => parts,
            Some(other) => return Err(format!("the value of an alternation is no list: {other:?}")),
        };
        while let [PgenValue::Array(only)] = parts {
            parts = only;
        }
        let (from, mut highest) = (self.number, self.number);
        let mut read = Vec::new();
        let mut one = |tree: &mut Self, value: Option<&PgenValue<'_>>| -> Fit<()> {
            if renumbers {
                highest = highest.max(tree.number);
                tree.number = from;
            }
            let mut items = Vec::new();
            if let Some(value) = value {
                tree.sequence(value, &mut items)?;
            }
            read.push(items);
            Ok(())
        };
        one(self, parts.first())?;
        if let Some(PgenValue::Array(rest)) = parts.get(1) {
            for entry in *rest {
                match entry {
                    PgenValue::Array([.., alternative]) => one(self, Some(alternative))?,
                    other => return Err(format!("an alternative after the first is no list: {other:?}")),
                }
            }
        }
        if renumbers {
            self.number = self.number.max(highest);
        }
        Ok(read)
    }

    /// A value in the place of one node.
    fn item(&mut self, value: &PgenValue<'_>) -> Fit<Item> {
        let measure = self.measure;
        let once = |node| Item { node, times: None };
        let row = match value {
            PgenValue::Array([]) | PgenValue::Null => return Ok(once(self.push(Size::Between(0, 0)))),
            PgenValue::Object(_) => measure.rows.iter().find(|row| row.fits(value)),
            _ => None,
        };
        let Some(row) = row else {
            return Ok(once(self.push(Size::Between(measure.otherwise, measure.otherwise))));
        };
        let outside = self.inside;
        let mut target = None;
        if row.target {
            let index = self.targets.len();
            let numbered = *self.numbered.get(index).ok_or_else(|| {
                format!("the tree has more nodes a reference can name than the {} facts recorded for them", index)
            })?;
            let number = numbered.then(|| {
                self.number += 1;
                self.number
            });
            self.targets.push(Target { node: 0, number, stands_in: outside });
            if let Some(number) = number {
                self.by_number.entry(number).or_insert(index);
                if let Some(name) = row.named.as_ref().and_then(|path| text_at(value, path)) {
                    self.by_name.entry(name).or_default().push(index);
                }
            }
            target = Some(index);
            self.inside = target;
        }
        if row.apart != TreeMeasureApart::No {
            self.holding.push(Vec::new());
        }
        let place = self.bounded;
        if row.apart == TreeMeasureApart::Bounded {
            self.bounded += 1;
        }
        self.renumbered |= row.renumbers;

        let mut times = None;
        let size = match &row.size {
            TreeMeasureSize::Between(least, most) => Size::Between(*least, *most),
            TreeMeasureSize::Unlimited => Size::Unlimited,
            TreeMeasureSize::Ends => Size::Ends,
            TreeMeasureSize::Count(path) => match field(value, path) {
                Some(PgenValue::Array(items)) => Size::Between(items.len() as u64, items.len() as u64),
                other => return Err(format!("the field {} to count is no list: {other:?}", path.join("."))),
            },
            TreeMeasureSize::Items(paths) => Size::Sum(self.fields(value, paths)?),
            TreeMeasureSize::Alternatives(path) => Size::Widest(self.alternatives(field(value, path), row.renumbers)?),
            TreeMeasureSize::Branches(branches) => {
                let mut read = Vec::new();
                for (index, paths) in branches.iter().enumerate() {
                    if index == 0 || paths.iter().any(|path| !is_empty(field(value, path))) {
                        read.push(self.fields(value, paths)?);
                    }
                }
                Size::Widest(read)
            }
            TreeMeasureSize::Repeat { of, least, most } => {
                let inner = match field(value, of) {
                    Some(inner) => self.item(inner)?,
                    None => return Err(format!("a repeated node has no field {}", of.join("."))),
                };
                let number = |path: &FieldPath| text_at(value, path).and_then(|text| text.parse::<u64>().ok());
                times = match (field(value, least), field(value, most)) {
                    (None, None) => None,
                    (Some(_), Some(PgenValue::Null)) if number(least).is_some() => Some((number(least).unwrap_or(0), None)),
                    (Some(_), Some(_)) if number(least).is_some() && number(most).is_some() => {
                        Some((number(least).unwrap_or(0), number(most)))
                    }
                    (least, most) => return Err(format!("a repetition is no pair of numbers: {least:?}, {most:?}")),
                };
                Size::Sum(vec![inner])
            }
            TreeMeasureSize::Number { number, sign, one_target } => {
                let text = text_at(value, number)
                    .ok_or_else(|| format!("a reference has no number at {}", number.join(".")))?;
                let count = text.parse::<u64>().ok();
                let sign = sign.as_ref().and_then(|path| text_at(value, path)).unwrap_or_default();
                let number = match &self.measure.signs {
                    _ if sign.is_empty() => count,
                    Some((back, _)) if sign == *back => count.and_then(|count| (self.number + 1).checked_sub(count)),
                    Some((_, ahead)) if sign == *ahead => count.and_then(|count| self.number.checked_add(count)),
                    _ => return Err(format!("a reference has the sign `{sign}`")),
                };
                Size::Refers(Reference { to: ReferenceTo::Number(number), one_target: *one_target, stands_in: self.inside })
            }
            TreeMeasureSize::Name { name, one_target } => {
                let name = text_at(value, name).ok_or_else(|| format!("a reference has no name at {}", name.join(".")))?;
                Size::Refers(Reference { to: ReferenceTo::Name(name), one_target: *one_target, stands_in: self.inside })
            }
        };
        self.fields(value, &row.within)?;

        // A repetition needs no node of its own, unless the node it repeats is itself repeated.
        let node = match size {
            Size::Sum(items) if matches!(row.size, TreeMeasureSize::Repeat { .. }) && items[0].times.is_none() => items[0].node,
            size => self.push(size),
        };
        let holds = if row.apart == TreeMeasureApart::No { Vec::new() } else { self.holding.pop().unwrap_or_default() };
        if row.apart != TreeMeasureApart::No {
            self.nodes[node].apart = row.apart;
            self.nodes[node].bounded = place;
        }
        match row.apart {
            TreeMeasureApart::No => {}
            TreeMeasureApart::Free => {
                if let Some(around) = self.holding.last_mut() {
                    around.extend(holds.iter().copied());
                }
                self.nodes[node].holds = holds;
            }
            TreeMeasureApart::Bounded => {
                if let Some(around) = self.holding.last_mut() {
                    around.push(once(node));
                }
            }
        }
        if let Some(index) = target {
            self.targets[index].node = node;
            self.nodes[node].target = target;
        }
        self.inside = outside;
        Ok(Item { node, times })
    }
}

/// A sequence being added up, or the alternatives it is one of.
enum Frame<'t> {
    Sequence { items: &'t [Item], next: usize, least: u64, most: u64 },
    Widest { node: NodeId, alternatives: &'t [Vec<Item>], next: usize, least: u64, most: u64, varies: bool, by_reference: Option<usize> },
}

struct Evaluation<'t, 'm> {
    tree: &'t Tree<'m>,
    read: u64,
    /// The length of a target, once known. Not kept where numbers repeat.
    known: Vec<Option<(u64, u64)>>,
    /// The targets a reference is being followed into.
    followed: Vec<bool>,
    /// The bounded nodes being measured, the outermost first.
    measured: Vec<usize>,
}

impl<'t, 'm> Evaluation<'t, 'm> {
    /// The target a reference names: `None` where it names none whose length can be told.
    fn target_of(&self, reference: &Reference) -> Option<usize> {
        let tree = self.tree;
        if reference.one_target && tree.renumbered {
            return None;
        }
        let target = match &reference.to {
            ReferenceTo::Number(number) => *tree.by_number.get(&(*number)?)?,
            ReferenceTo::Name(name) => {
                let named = tree.by_name.get(name)?;
                let first = *named.first()?;
                if reference.one_target && named.iter().any(|&other| tree.targets[other].number != tree.targets[first].number) {
                    return None;
                }
                first
            }
        };
        let mut around = reference.stands_in;
        while let Some(index) = around {
            if index == target {
                return None;
            }
            around = tree.targets[index].stands_in;
        }
        (!self.followed[target]).then_some(target)
    }

    /// Adds to a sequence, whose length never passes the longest one allowed.
    fn add(&self, total: (&mut u64, &mut u64), least: u64, most: u64) -> Result<(), TreeMeasureFinding> {
        *total.0 = total.0.saturating_add(least);
        *total.1 = total.1.saturating_add(most);
        if *total.1 > self.tree.measure.longest { Err(TreeMeasureFinding::TooLong) } else { Ok(()) }
    }

    /// Adds one node and its repetition. The node is counted once before the repetition is, as a reader does who adds
    /// up from the left: `a{0}` after 65,535 others is too long.
    fn add_item(
        &self,
        (total_least, total_most): (&mut u64, &mut u64),
        (least, most): (u64, u64),
        times: Option<(u64, Option<u64>)>,
    ) -> Result<(), TreeMeasureFinding> {
        self.add((total_least, total_most), least, most)?;
        let Some((from, to)) = times else {
            return Ok(());
        };
        let to = to.ok_or(TreeMeasureFinding::NoLimit)?;
        let more_least = if from == 0 {
            *total_least -= least;
            0
        } else {
            (from - 1).saturating_mul(least)
        };
        let more_most = if to == 0 {
            *total_most -= most;
            0
        } else {
            (to - 1).saturating_mul(most)
        };
        self.add((total_least, total_most), more_least, more_most)
    }

    /// Measures the bounded nodes of a list, each with the bounded nodes it holds.
    fn run(&mut self, bounded: &'t [Item]) -> Result<(), TreeMeasureFinding> {
        let tree = self.tree;
        let mut frames = vec![Frame::Sequence { items: bounded, next: 0, least: 0, most: 0 }];
        // The length of the frame just closed, for the sequence below it.
        let mut closed: Option<(u64, u64)> = None;
        while let Some(frame) = frames.last_mut() {
            match frame {
                Frame::Sequence { items, next, least, most } => {
                    if let Some(length) = closed.take() {
                        self.add_item((least, most), length, items[*next - 1].times)?;
                    }
                    let Some(item) = items.get(*next).copied() else {
                        closed = Some((*least, *most));
                        frames.pop();
                        continue;
                    };
                    *next += 1;
                    let mut id = item.node;
                    let mut by_reference = None;
                    if let Size::Refers(reference) = &tree.nodes[id].size {
                        let target = self.target_of(reference).ok_or(TreeMeasureFinding::NoLimit)?;
                        id = tree.targets[target].node;
                        by_reference = Some(target);
                    }
                    let node = &tree.nodes[id];
                    if node.apart == TreeMeasureApart::Free {
                        frames.push(Frame::Sequence { items: &node.holds, next: 0, least: 0, most: 0 });
                        continue;
                    }
                    if let Some(length) = node.target.and_then(|target| self.known[target]) {
                        self.add_item((least, most), length, item.times)?;
                        continue;
                    }
                    match &node.size {
                        Size::Between(from, to) => self.add_item((least, most), (*from, *to), item.times)?,
                        Size::Unlimited | Size::Refers(_) => return Err(TreeMeasureFinding::NoLimit),
                        Size::Ends if item.times.is_some() => self.add_item((least, most), (0, 0), item.times)?,
                        Size::Ends => *next = items.len().max(*next),
                        Size::Sum(items) => frames.push(Frame::Sequence { items, next: 0, least: 0, most: 0 }),
                        Size::Widest(alternatives) => {
                            if let Some(target) = by_reference {
                                self.followed[target] = true;
                            }
                            if node.apart == TreeMeasureApart::Bounded {
                                self.measured.push(node.bounded);
                            }
                            frames.push(Frame::Widest { node: id, alternatives, next: 0, least: u64::MAX, most: 0, varies: false, by_reference });
                        }
                    }
                }
                Frame::Widest { node, alternatives, next, least, most, varies, by_reference } => {
                    if let Some((from, to)) = closed.take() {
                        *least = (*least).min(from);
                        *most = (*most).max(to);
                        *varies |= from != to;
                    }
                    if let Some(items) = alternatives.get(*next) {
                        *next += 1;
                        self.read += 1;
                        if self.read > tree.measure.alternatives_read {
                            return Err(TreeMeasureFinding::TooManyAlternatives);
                        }
                        frames.push(Frame::Sequence { items, next: 0, least: 0, most: 0 });
                        continue;
                    }
                    let (node, mut length, varies, by_reference) = (&tree.nodes[*node], (*least, *most), *varies, *by_reference);
                    if node.apart == TreeMeasureApart::Bounded {
                        if varies && length.1 > tree.measure.longest_if_varies {
                            return Err(TreeMeasureFinding::VariesTooFar);
                        }
                        self.measured.pop();
                        length = (0, 0);
                    }
                    if let Some(target) = node.target.filter(|_| !tree.renumbered) {
                        self.known[target] = Some(length);
                    }
                    if let Some(target) = by_reference {
                        self.followed[target] = false;
                    }
                    closed = Some(length);
                    frames.pop();
                }
            }
        }
        Ok(())
    }
}

impl TreeMeasure {
    /// Reads a tree. `numbered` says, for each node a `target` row fits and in the order of the text, whether it has a
    /// number.
    pub fn read(&self, root: &PgenValue<'_>, numbered: &[bool]) -> TreeMeasureVerdict {
        let mut tree = Tree {
            measure: self,
            numbered,
            nodes: Vec::new(),
            targets: Vec::new(),
            by_number: HashMap::new(),
            by_name: HashMap::new(),
            number: 0,
            renumbered: false,
            bounded: 0,
            holding: vec![Vec::new()],
            inside: None,
        };
        let compiled = match field(root, &self.at) {
            Some(value) => tree.alternatives(Some(value), false).map(|_| ()),
            None => tree.item(root).map(|_| ()),
        };
        if let Err(misfit) = compiled {
            return TreeMeasureVerdict::DoesNotFit(misfit);
        }
        if tree.targets.len() != numbered.len() {
            return TreeMeasureVerdict::DoesNotFit(format!(
                "the tree has {} nodes a reference can name and {} facts are recorded for them",
                tree.targets.len(),
                numbered.len()
            ));
        }
        let bounded = tree.holding.pop().unwrap_or_default();
        let targets = tree.targets.len();
        let mut evaluation =
            Evaluation { tree: &tree, read: 0, known: vec![None; targets], followed: vec![false; targets], measured: Vec::new() };
        match evaluation.run(&bounded) {
            Ok(()) => TreeMeasureVerdict::Holds,
            Err(finding) => TreeMeasureVerdict::Broken { bounded: evaluation.measured.last().copied().unwrap_or(0), finding },
        }
    }
}

/// The payload of one `@tree_measure:`, as the grammar writes it.
pub(crate) struct Payload;

impl Payload {
    const TABLE_KEYS: &'static [&'static str] = &[
        "name", "at", "otherwise", "longest", "longest_if_varies", "alternatives_read", "numbered_by", "unnumbered_by", "signs", "rows",
        "like",
    ];
    /// The keys that say how long a node is: a row has one of them.
    const SIZE_KEYS: &'static [&'static str] =
        &["length", "ends", "count", "items", "alternatives", "branches", "repeat", "refers_to_number", "refers_to_name"];
    const OTHER_ROW_KEYS: &'static [&'static str] =
        &["when", "least", "most", "sign", "one_target", "apart", "bounded", "target", "named", "renumbers", "within"];

    pub(crate) fn read(payload: &UnifiedSemanticValue) -> Result<DeclaredMeasure, String> {
        let table = Self::object(payload, "the table")?;
        for (key, _) in &table {
            if !Self::TABLE_KEYS.contains(key) {
                return Err(format!("`{key}` is no key of the table (its keys: {})", Self::TABLE_KEYS.join(", ")));
            }
        }
        let get = |key: &str| Self::get(&table, key);
        let name = Self::text(get("name").ok_or("the table has no `name`")?, "name")?;
        let number = |key: &str| Self::number(get(key).ok_or(format!("`{name}` has no `{key}`"))?, key);
        let kind = |key: &str| get(key).map(|value| Self::text(value, key)).transpose();
        let UnifiedSemanticValue::Array(rows) = get("rows").ok_or(format!("`{name}` has no `rows`"))? else {
            return Err("`rows` is no list".to_string());
        };
        let rows = rows
            .iter()
            .enumerate()
            .map(|(index, row)| Self::row(row).map_err(|err| format!("row {} of `{name}`: {err}", index + 1)))
            .collect::<Result<Vec<_>, _>>()?;
        if let Some(like) = get("like") {
            let like = Self::text(like, "like")?;
            if table.len() != 3 {
                return Err(format!("`{name}` is like `{like}`, so it has `name`, `like` and `rows` and nothing else"));
            }
            if rows.is_empty() {
                return Err(format!("`{name}` is like `{like}` and has no row of its own, so it is that table"));
            }
            return Ok(DeclaredMeasure::Like { name, like, rows });
        }
        Self::checked(TreeMeasure {
            at: Self::path(get("at").ok_or(format!("`{name}` has no `at`"))?, "at")?,
            otherwise: number("otherwise")?,
            longest: number("longest")?,
            longest_if_varies: number("longest_if_varies")?,
            alternatives_read: number("alternatives_read")?,
            number_kind: kind("numbered_by")?,
            unnumbered_kind: kind("unnumbered_by")?,
            signs: get("signs")
                .map(|signs| {
                    let signs = Self::object(signs, "`signs`")?;
                    let sign = |key: &str| Self::text(Self::get(&signs, key).ok_or(format!("`signs` has no `{key}`"))?, key);
                    let (back, ahead) = (sign("back")?, sign("ahead")?);
                    if signs.len() != 2 || back.is_empty() || ahead.is_empty() || back == ahead {
                        return Err("`signs` is two different texts, `back` and `ahead`".to_string());
                    }
                    Ok((back, ahead))
                })
                .transpose()?,
            rows,
            name,
        })
        .map(DeclaredMeasure::Whole)
    }

    /// What has to be true of a table as a whole.
    fn checked(measure: TreeMeasure) -> Result<TreeMeasure, String> {
        let any = |test: fn(&TreeMeasureRow) -> bool| measure.rows.iter().any(test);
        if !any(|row| row.apart == TreeMeasureApart::Bounded) {
            return Err(format!("no row of `{}` is `bounded`, so it could never be broken", measure.name));
        }
        if any(|row| row.target) != measure.number_kind.is_some() {
            return Err(format!("`{}` needs `numbered_by` and a row with `target: true`, or neither", measure.name));
        }
        if any(|row| matches!(&row.size, TreeMeasureSize::Number { sign: Some(_), .. })) != measure.signs.is_some() {
            return Err(format!("`{}` needs `signs: {{ back: …, ahead: … }}` and a row with `sign`, or neither", measure.name));
        }
        if measure.unnumbered_kind.is_some() && measure.number_kind.is_none() {
            return Err(format!("`{}` has `unnumbered_by` without `numbered_by`", measure.name));
        }
        Ok(measure)
    }

    fn row(row: &UnifiedSemanticValue) -> Result<TreeMeasureRow, String> {
        let row = Self::object(row, "a row")?;
        for (key, _) in &row {
            if !Self::SIZE_KEYS.contains(key) && !Self::OTHER_ROW_KEYS.contains(key) {
                return Err(format!("`{key}` is no key of a row"));
            }
        }
        let get = |key: &str| Self::get(&row, key);
        let path = |key: &str| Self::path(get(key).ok_or(format!("it needs `{key}`"))?, key);
        let optional = |key: &str| get(key).map(|value| Self::path(value, key)).transpose();
        let flag = |key: &str| match get(key) {
            None => Ok(false),
            Some(UnifiedSemanticValue::Boolean(value)) => Ok(*value),
            Some(other) => Err(format!("`{key}` is true or false, not {other:?}")),
        };
        let only_with = |key: &str, owners: &[&str]| {
            if get(key).is_some() && !owners.iter().any(|owner| get(owner).is_some()) {
                return Err(format!("`{key}` stands only beside `{}`", owners.join("` or `")));
            }
            Ok(())
        };
        only_with("least", &["repeat"])?;
        only_with("most", &["repeat"])?;
        only_with("sign", &["refers_to_number"])?;
        only_with("one_target", &["refers_to_number", "refers_to_name"])?;
        only_with("named", &["target"])?;
        only_with("renumbers", &["alternatives"])?;

        let sizes: Vec<&str> = Self::SIZE_KEYS.iter().copied().filter(|key| get(key).is_some()).collect();
        let [size_key] = sizes.as_slice() else {
            return Err(format!("it has to say how long the node is with one of {}, and has {}", Self::SIZE_KEYS.join(", "), sizes.len()));
        };
        let value = get(size_key).ok_or("unreachable: the key was found above")?;
        let size = match *size_key {
            "length" => match value {
                UnifiedSemanticValue::Array(ends) => {
                    let [least, most] = ends.as_slice() else {
                        return Err("`length` is a number, `[least, most]` or `unlimited`".to_string());
                    };
                    let (least, most) = (Self::number(least, "length")?, Self::number(most, "length")?);
                    if least > most {
                        return Err(format!("`length` goes from {least} down to {most}"));
                    }
                    TreeMeasureSize::Between(least, most)
                }
                other if Self::text(other, "length")? == "unlimited" => TreeMeasureSize::Unlimited,
                other => Self::number(other, "length").map(|length| TreeMeasureSize::Between(length, length))?,
            },
            "ends" if flag("ends")? => TreeMeasureSize::Ends,
            "ends" => return Err("`ends` is true or is not there".to_string()),
            "count" => TreeMeasureSize::Count(path("count")?),
            "items" => TreeMeasureSize::Items(Self::paths(value, "items")?),
            "alternatives" => TreeMeasureSize::Alternatives(path("alternatives")?),
            "branches" => match value {
                UnifiedSemanticValue::Array(branches) if !branches.is_empty() => {
                    TreeMeasureSize::Branches(branches.iter().map(|branch| Self::paths(branch, "branches")).collect::<Result<_, _>>()?)
                }
                other => return Err(format!("`branches` is a list of alternatives, not {other:?}")),
            },
            "repeat" => TreeMeasureSize::Repeat { of: path("repeat")?, least: path("least")?, most: path("most")? },
            "refers_to_number" => TreeMeasureSize::Number {
                number: path("refers_to_number")?,
                sign: optional("sign")?,
                one_target: flag("one_target")?,
            },
            _ => TreeMeasureSize::Name { name: path("refers_to_name")?, one_target: flag("one_target")? },
        };
        let (apart, bounded, target) = (flag("apart")?, flag("bounded")?, flag("target")?);
        let measured_alternatives = matches!(size, TreeMeasureSize::Alternatives(_) | TreeMeasureSize::Branches(_));
        if (apart || bounded || target) && !measured_alternatives {
            return Err("`apart`, `bounded` and `target` stand beside `alternatives` or `branches`".to_string());
        }
        let when = match get("when") {
            None => return Err("it needs `when`: the nodes it fits".to_string()),
            Some(when) => Self::object(when, "`when`")?
                .into_iter()
                .map(|(key, texts)| {
                    let texts = match texts {
                        UnifiedSemanticValue::Array(texts) if !texts.is_empty() => {
                            texts.iter().map(|text| Self::text(text, key)).collect::<Result<Vec<_>, _>>()?
                        }
                        text => vec![Self::text(text, key)?],
                    };
                    Ok((Self::split(key)?, texts))
                })
                .collect::<Result<Vec<_>, String>>()?,
        };
        Ok(TreeMeasureRow {
            when,
            size,
            apart: if bounded {
                TreeMeasureApart::Bounded
            } else if apart {
                TreeMeasureApart::Free
            } else {
                TreeMeasureApart::No
            },
            target,
            named: optional("named")?,
            renumbers: flag("renumbers")?,
            within: get("within").map(|value| Self::paths(value, "within")).transpose()?.unwrap_or_default(),
        })
    }

    fn object<'a>(value: &'a UnifiedSemanticValue, what: &str) -> Result<Vec<(&'a str, &'a UnifiedSemanticValue)>, String> {
        let UnifiedSemanticValue::Object(properties) = value else {
            return Err(format!("{what} is no object: {value:?}"));
        };
        let mut pairs: Vec<(&str, &UnifiedSemanticValue)> = Vec::with_capacity(properties.len());
        for property in properties {
            let key = property.key.trim();
            if pairs.iter().any(|(other, _)| *other == key) {
                return Err(format!("{what} has `{key}` twice"));
            }
            pairs.push((key, &property.value));
        }
        if pairs.is_empty() {
            return Err(format!("{what} is empty"));
        }
        Ok(pairs)
    }

    fn get<'a>(pairs: &[(&'a str, &'a UnifiedSemanticValue)], key: &str) -> Option<&'a UnifiedSemanticValue> {
        pairs.iter().find(|(name, _)| *name == key).map(|(_, value)| *value)
    }

    fn text(value: &UnifiedSemanticValue, key: &str) -> Result<String, String> {
        match value {
            UnifiedSemanticValue::String(text)
            | UnifiedSemanticValue::Identifier(text)
            | UnifiedSemanticValue::RuleReference(text)
            | UnifiedSemanticValue::Number(text) => Ok(text.trim().to_string()),
            // The payload keeps no spelling of such a word: `no` and `off` are both `false` here. As a text it would fit
            // nothing, and no one would be told.
            UnifiedSemanticValue::Boolean(_) | UnifiedSemanticValue::Null => Err(format!(
                "`{key}` is one text, and a bare word such as `true`, `no`, `on` or `none` is read as a value: write it in quotes"
            )),
            other => Err(format!("`{key}` is one text, not {other:?}")),
        }
    }

    fn number(value: &UnifiedSemanticValue, key: &str) -> Result<u64, String> {
        let text = Self::text(value, key)?;
        text.parse().map_err(|_| format!("`{key}` is a whole number, not `{text}`"))
    }

    fn split(text: &str) -> Result<FieldPath, String> {
        let path: FieldPath = text.split('.').map(str::to_string).collect();
        if path.iter().any(|name| name.is_empty() || name.contains(char::is_whitespace)) {
            return Err(format!("`{text}` names no field"));
        }
        Ok(path)
    }

    fn path(value: &UnifiedSemanticValue, key: &str) -> Result<FieldPath, String> {
        Self::split(&Self::text(value, key)?)
    }

    fn paths(value: &UnifiedSemanticValue, key: &str) -> Result<Vec<FieldPath>, String> {
        match value {
            UnifiedSemanticValue::Array(paths) if !paths.is_empty() => paths.iter().map(|path| Self::path(path, key)).collect(),
            UnifiedSemanticValue::Array(_) => Err(format!("`{key}` names no field")),
            one => Ok(vec![Self::path(one, key)?]),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast_pipeline::{NodeArena, UnifiedSemanticAST};

    const ROWS: &str = r##"rows: [
        { when: { kind: times }, repeat: of, least: least, most: most },
        { when: { kind: group, name: [x, y] }, alternatives: body, target: true, named: name },
        { when: { kind: group }, alternatives: body, target: true },
        { when: { kind: region }, alternatives: body, renumbers: true },
        { when: { kind: bounded }, alternatives: body, bounded: true },
        { when: { kind: ahead }, alternatives: body, apart: true },
        { when: { kind: choice, test: missing }, length: 0, within: ["yes", "no"] },
        { when: { kind: choice }, branches: [[test, "yes"], "no"] },
        { when: { kind: word }, count: letters },
        { when: { kind: pair }, items: [first, second] },
        { when: { kind: stop }, ends: true },
        { when: { kind: line }, length: [1, 2] },
        { when: { kind: all }, length: unlimited },
        { when: { kind: ref }, refers_to_number: at.number, sign: at.sign },
        { when: { kind: same }, refers_to_number: at.number, one_target: true },
        { when: { kind: call }, refers_to_name: name },
        { when: { kind: again }, refers_to_name: name, one_target: true }
    ]"##;

    fn payload(text: &str) -> Result<TreeMeasure, String> {
        let ast = UnifiedSemanticAST::from_named_payload("tree_measure", text);
        Payload::read(ast.structured_value().ok_or("no structured value")?)?.table(&[])
    }

    fn measure() -> TreeMeasure {
        payload(&format!(
            "{{ name: width, at: body, otherwise: 1, longest: 9, longest_if_varies: 4, alternatives_read: 2100, \
             numbered_by: grp, unnumbered_by: plain, signs: {{ back: \"-\", ahead: \"+\" }}, {ROWS} }}"
        ))
        .expect("the table is well formed")
    }

    fn read(body: serde_json::Value, numbered: &[bool]) -> TreeMeasureVerdict {
        let arena = NodeArena::new();
        measure().read(&PgenValue::from_serde(&serde_json::json!({ "body": body }), &arena), numbered)
    }

    /// `[first, [["|", second], …]]` of sequences.
    fn alternatives(all: &[serde_json::Value]) -> serde_json::Value {
        let rest: Vec<_> = all[1..].iter().map(|one| serde_json::json!(["|", one])).collect();
        serde_json::json!([all[0], rest])
    }

    fn bounded(items: serde_json::Value) -> serde_json::Value {
        serde_json::json!({ "kind": "bounded", "body": alternatives(&[items]) })
    }

    fn judged(items: serde_json::Value) -> Option<TreeMeasureFinding> {
        match read(alternatives(&[serde_json::json!([bounded(items)])]), &[]) {
            TreeMeasureVerdict::Holds => None,
            TreeMeasureVerdict::Broken { bounded: 0, finding } => Some(finding),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn each_kind_of_row_has_its_length() {
        use TreeMeasureFinding::*;
        let a = serde_json::json!({ "kind": "letter" });
        let line = serde_json::json!({ "kind": "line" });
        let stop = serde_json::json!({ "kind": "stop" });
        let times = |of: &serde_json::Value, least: u64, most: serde_json::Value| {
            serde_json::json!({ "kind": "times", "of": of, "least": least, "most": most })
        };
        let word = |letters: usize| serde_json::json!({ "kind": "word", "letters": vec!["w"; letters] });
        for (items, found) in [
            (serde_json::json!([]), None),
            (serde_json::json!([a, a]), None),
            (serde_json::json!([[a, "between"], [[a]]]), None),
            (serde_json::json!([word(9)]), None),
            (serde_json::json!([word(9), a]), Some(TooLong)),
            (serde_json::json!([{ "kind": "pair", "first": word(8), "second": line }]), Some(TooLong)),
            (serde_json::json!([line, a, a]), None),
            (serde_json::json!([line, word(3)]), Some(VariesTooFar)),
            (serde_json::json!([{ "kind": "all" }]), Some(NoLimit)),
            (serde_json::json!([times(&a, 9, 9.into())]), None),
            (serde_json::json!([times(&a, 10, 10.into())]), Some(TooLong)),
            (serde_json::json!([times(&a, 0, 4.into())]), None),
            (serde_json::json!([times(&a, 0, 5.into())]), Some(VariesTooFar)),
            (serde_json::json!([times(&a, 0, serde_json::Value::Null)]), Some(NoLimit)),
            // A node is counted once before its repetition is.
            (serde_json::json!([word(9), times(&a, 0, 0.into())]), Some(TooLong)),
            (serde_json::json!([times(&word(9), 0, 0.into()), word(9)]), None),
            (serde_json::json!([times(&times(&a, 2, 2.into()), 4, 4.into())]), None),
            (serde_json::json!([times(&times(&a, 2, 2.into()), 5, 5.into())]), Some(TooLong)),
            (serde_json::json!([{ "kind": "times", "of": a }]), None),
            (serde_json::json!([times(&a, u64::MAX, u64::MAX.into())]), Some(TooLong)),
            // What stands after `ends` counts no more.
            (serde_json::json!([a, { "kind": "stop" }, { "kind": "all" }]), None),
            (serde_json::json!([a, { "kind": "times", "of": stop }, { "kind": "all" }]), None),
            // A repeated one stands in its own repetition: what is behind that counts.
            (serde_json::json!([a, times(&stop, 1, 1.into()), { "kind": "all" }]), Some(NoLimit)),
            (serde_json::json!([a, times(&stop, 0, 1.into()), a]), None),
            (serde_json::json!([a, times(&stop, 2, 2.into()), word(9)]), Some(TooLong)),
            (serde_json::json!([a, times(&stop, 1, serde_json::Value::Null)]), Some(NoLimit)),
            // A node set apart adds nothing, and nothing limits it.
            (serde_json::json!([{ "kind": "ahead", "body": alternatives(&[serde_json::json!([{ "kind": "all" }])]) }]), None),
            (serde_json::json!([bounded(serde_json::json!([word(9)])), word(9)]), None),
            // Branches: the second is not there, is there and empty, is there.
            (serde_json::json!([{ "kind": "choice", "test": a, "yes": [word(4)], "no": [] }]), None),
            (serde_json::json!([{ "kind": "choice", "test": a, "yes": [word(4)], "no": ["|"] }]), Some(VariesTooFar)),
            (serde_json::json!([{ "kind": "choice", "test": a, "yes": [word(4)], "no": ["|", [word(5)]] }]), None),
            (serde_json::json!([{ "kind": "choice", "test": "missing", "yes": [{ "kind": "all" }], "no": [] }]), None),
        ] {
            assert_eq!(judged(items.clone()), found, "{items}");
        }
        // Alternatives of the bounded node itself may differ; what varies is one of them.
        let two = |first: serde_json::Value, second: serde_json::Value| {
            let body = alternatives(&[first, second]);
            read(alternatives(&[serde_json::json!([{ "kind": "bounded", "body": body }])]), &[])
        };
        assert_eq!(two(serde_json::json!([a]), serde_json::json!([word(9)])), TreeMeasureVerdict::Holds);
        assert_eq!(
            two(serde_json::json!([line]), serde_json::json!([word(9)])),
            TreeMeasureVerdict::Broken { bounded: 0, finding: VariesTooFar }
        );
    }

    /// Each text is the spelling of a tree: `(`…`)` a target with a number, `{`…`}` one without, `[`…`]` a region whose
    /// alternatives number alike, `<`…`>` a bounded node, `*` any length, and a reference as a word.
    #[test]
    fn a_reference_has_the_length_of_the_target_it_names() {
        fn node(text: &mut std::iter::Peekable<std::str::SplitWhitespace<'_>>, numbered: &mut Vec<bool>) -> serde_json::Value {
            let mut all = vec![Vec::new()];
            while let Some(&word) = text.peek() {
                if matches!(word, ")" | "}" | "]" | ">") {
                    break;
                }
                text.next();
                if word == "|" {
                    all.push(Vec::new());
                    continue;
                }
                let mut inner = |kind: &str, name: Option<&str>, counts: Option<bool>, numbered: &mut Vec<bool>| {
                    numbered.extend(counts);
                    let body = node(text, numbered);
                    text.next();
                    match name {
                        Some(name) => serde_json::json!({ "kind": kind, "name": name, "body": body }),
                        None => serde_json::json!({ "kind": kind, "body": body }),
                    }
                };
                let item = match word {
                    "(" => inner("group", None, Some(true), numbered),
                    "x(" => inner("group", Some("x"), Some(true), numbered),
                    "{" => inner("group", None, Some(false), numbered),
                    "[" => inner("region", None, None, numbered),
                    "<" => inner("bounded", None, None, numbered),
                    "*" => serde_json::json!({ "kind": "all" }),
                    "x" => serde_json::json!({ "kind": "call", "name": "x" }),
                    "=x" => serde_json::json!({ "kind": "again", "name": "x" }),
                    "a" => serde_json::json!({ "kind": "letter" }),
                    number => match number.strip_prefix('=') {
                        Some(number) => serde_json::json!({ "kind": "same", "at": { "number": number } }),
                        None => {
                            let sign = if number.starts_with(['+', '-']) { &number[..1] } else { "" };
                            serde_json::json!({ "kind": "ref", "at": { "number": &number[sign.len()..], "sign": sign } })
                        }
                    },
                };
                all.last_mut().expect("one alternative is open").push(item);
            }
            alternatives(&all.into_iter().map(serde_json::Value::from).collect::<Vec<_>>())
        }
        for (text, broken) in [
            ("( a ) ( * ) < 1 >", None),
            ("( a ) ( * ) < 2 >", Some(0)),
            ("( a ) ( * ) < -2 >", None),
            ("( a ) ( * ) < -1 >", Some(0)),
            ("( * ) < +1 > ( a )", None),
            ("( a ) < +1 > ( * )", Some(0)),
            ("( a ) < -2 >", Some(0)),
            ("( a ) < 0 >", Some(0)),
            ("( a ) < 2 >", Some(0)),
            ("{ * } ( a ) < 1 >", None),
            ("{ a } ( * ) < 1 >", Some(0)),
            ("( < a > ) < a > < 1 * >", Some(2)),
            // It stands in what it names, or comes back to it.
            ("( a < 1 > )", Some(0)),
            ("< ( 2 ) > ( 1 )", Some(0)),
            ("< ( 2 ) 2 > ( a )", None),
            // Alternatives that number alike: the first group with the number, unless one target is wanted.
            ("[ ( a ) | ( * ) ] < 1 >", None),
            ("[ ( * ) | ( a ) ] < 1 >", Some(0)),
            ("[ ( a ) | ( a ) ] ( * ) < 2 >", Some(0)),
            ("[ ( a ) | a ] < =1 >", Some(0)),
            ("( a ) < =1 >", None),
            // Names.
            ("x( a ) < x =x >", None),
            ("x( a ) x( * ) < x >", None),
            ("x( a ) x( a ) < =x >", Some(0)),
            ("( a ) < x >", Some(0)),
        ] {
            let mut numbered = Vec::new();
            let tree = node(&mut text.split_whitespace().peekable(), &mut numbered);
            let verdict = read(tree, &numbered);
            let found = match verdict {
                TreeMeasureVerdict::Holds => None,
                TreeMeasureVerdict::Broken { bounded, finding: TreeMeasureFinding::NoLimit } => Some(bounded),
                ref other => panic!("{text}: {other:?}"),
            };
            assert_eq!(found, broken, "{text}");
        }
    }

    /// A chain of two thousand groups, each the next one's reference, read on a stack that holds a few hundred calls.
    #[test]
    fn a_long_chain_of_references_needs_no_stack() {
        const LINKS: usize = 2000;
        let chain = |links: usize| {
            let mut items = vec![bounded(serde_json::json!([{ "kind": "ref", "at": { "number": 1, "sign": "" } }]))];
            for link in 1..=links {
                let next = serde_json::json!({ "kind": "ref", "at": { "number": link + 1, "sign": "" } });
                let body = if link == links { serde_json::json!([]) } else { serde_json::json!([next]) };
                items.push(serde_json::json!({ "kind": "group", "body": alternatives(&[body]) }));
            }
            let body = alternatives(&[items.into()]);
            std::thread::Builder::new()
                .stack_size(192 * 1024)
                .spawn(move || read(body, &vec![true; links]))
                .expect("the thread starts")
                .join()
                .expect("the reading ends")
        };
        assert_eq!(chain(LINKS), TreeMeasureVerdict::Holds);
        assert_eq!(
            chain(LINKS + 200),
            TreeMeasureVerdict::Broken { bounded: 0, finding: TreeMeasureFinding::TooManyAlternatives }
        );
    }

    #[test]
    fn a_table_that_does_not_describe_the_tree_says_so() {
        let group = serde_json::json!([[{ "kind": "group", "body": [[], []] }], []]);
        for (body, numbered, said) in [
            (group.clone(), vec![], "more nodes a reference can name than the 0 facts"),
            (group, vec![true, true], "1 nodes a reference can name and 2 facts"),
            (serde_json::json!([[{ "kind": "times" }], []]), vec![], "no field of"),
            (serde_json::json!([[{ "kind": "word" }], []]), vec![], "letters to count is no list"),
            (serde_json::json!([[{ "kind": "ref" }], []]), vec![], "no number at at.number"),
            (serde_json::json!([[{ "kind": "times", "of": "a", "least": 1 }], []]), vec![], "no pair of numbers"),
        ] {
            match read(body.clone(), &numbered) {
                TreeMeasureVerdict::DoesNotFit(misfit) => assert!(misfit.contains(said), "{misfit}"),
                other => panic!("{body}: {other:?}"),
            }
        }
    }

    #[test]
    fn a_malformed_table_is_refused_with_its_reason() {
        let head = "name: w, at: body, otherwise: 1, longest: 9, longest_if_varies: 4, alternatives_read: 9";
        let bound = "{ when: { kind: b }, alternatives: body, bounded: true }";
        assert!(payload(&format!("{{ {head}, rows: [{bound}] }}")).is_ok());
        for (table, said) in [
            ("{ name: w }".to_string(), "has no `rows`"),
            (format!("{{ {head}, rows: [{bound}], color: 1 }}"), "`color` is no key"),
            (format!("{{ {head}, rows: [] }}"), "no row of `w` is `bounded`"),
            (format!("{{ {head}, numbered_by: g, rows: [{bound}] }}"), "or neither"),
            (format!("{{ {head}, unnumbered_by: g, rows: [{bound}] }}"), "without `numbered_by`"),
            (format!("{{ {head}, rows: [{bound}, {{ length: 1 }}] }}"), "row 2 of `w`: it needs `when`"),
            (format!("{{ {head}, rows: [{bound}, {{ when: {{ kind: a }} }}] }}"), "and has 0"),
            (format!("{{ {head}, rows: [{bound}, {{ when: {{ kind: a }}, length: 1, count: x }}] }}"), "and has 2"),
            (format!("{{ {head}, rows: [{bound}, {{ when: {{ kind: a }}, length: [2, 1] }}] }}"), "from 2 down to 1"),
            (format!("{{ {head}, rows: [{bound}, {{ when: {{ kind: a }}, length: long }}] }}"), "not `long`"),
            (format!("{{ {head}, rows: [{bound}, {{ when: {{ kind: a }}, length: 1, size: 2 }}] }}"), "`size` is no key"),
            (format!("{{ {head}, rows: [{bound}, {{ when: {{ kind: a }}, repeat: of }}] }}"), "it needs `least`"),
            (format!("{{ {head}, rows: [{bound}, {{ when: {{ kind: on }}, length: 1 }}] }}"), "write it in quotes"),
            (format!("{{ {head}, rows: [{bound}, {{ when: {{ kind: a }}, items: [yes, no] }}] }}"), "write it in quotes"),
            (format!("{{ {head}, rows: [{bound}, {{ when: {{ kind: a }}, length: 1, sign: s }}] }}"), "`sign` stands only beside"),
            (format!("{{ {head}, signs: {{ back: \"<\", ahead: \">\" }}, rows: [{bound}] }}"), "and a row with `sign`, or neither"),
            (format!("{{ {head}, signs: {{ back: \"<\" }}, rows: [{bound}] }}"), "`signs` has no `ahead`"),
            (format!("{{ {head}, signs: {{ back: \"<\", ahead: \"<\" }}, rows: [{bound}] }}"), "two different texts"),
            (
                format!("{{ {head}, rows: [{bound}, {{ when: {{ kind: a }}, refers_to_number: n, sign: s }}] }}"),
                "needs `signs:",
            ),
            (format!("{{ {head}, rows: [{bound}, {{ when: {{ kind: a }}, length: 1, apart: true }}] }}"), "stand beside `alternatives`"),
            (format!("{{ {head}, rows: [{bound}, {{ when: {{ kind: a }}, count: \"a..b\" }}] }}"), "names no field"),
        ] {
            let err = payload(&table).expect_err(&table);
            assert!(err.contains(said), "{table}: {err}");
        }
    }

    /// The rows of the derived table come first, so one of them overrules a row of the other, and the rest is the other's.
    #[test]
    fn a_table_like_another_has_its_rows_before_those_of_the_other() {
        let read = |text: &str| {
            let ast = UnifiedSemanticAST::from_named_payload("tree_measure", text);
            Payload::read(ast.structured_value().expect("structured"))
        };
        let base = "{ name: w, at: body, otherwise: 1, longest: 9, longest_if_varies: 4, alternatives_read: 9, \
                      rows: [{ when: { kind: b }, alternatives: body, bounded: true }, { when: { kind: a }, length: 2 }] }";
        let like = "{ name: v, like: w, rows: [{ when: { kind: a }, length: unlimited }] }";
        let declared = [read(like).expect("like"), read(base).expect("base")];
        let (v, w) = (declared[0].table(&declared).expect("v"), declared[1].table(&declared).expect("w"));
        assert_eq!((v.name.as_str(), v.rows.len(), w.rows.len()), ("v", 3, 2));
        assert_eq!((&v.rows[0].size, &v.rows[1..]), (&TreeMeasureSize::Unlimited, &w.rows[..]));
        assert_eq!(TreeMeasure { name: w.name.clone(), rows: w.rows.clone(), ..v.clone() }, w);
        for (text, said) in [
            ("{ name: v, like: w, at: body, rows: [{ when: { kind: a }, length: 1 }] }", "and nothing else"),
            ("{ name: v, like: w, rows: [] }", "no row of its own"),
            ("{ name: v, like: w }", "has no `rows`"),
        ] {
            let err = read(text).expect_err(text);
            assert!(err.contains(said), "{text}: {err}");
        }
        for (text, said) in [
            ("{ name: v, like: x, rows: [{ when: { kind: a }, length: 1 }] }", "no table of its own has that name"),
            ("{ name: v, like: v, rows: [{ when: { kind: a }, length: 1 }] }", "no table of its own has that name"),
            ("{ name: v, like: w, rows: [{ when: { kind: a }, refers_to_number: n, sign: s }] }", "needs `signs:"),
        ] {
            let derived = read(text).expect("it reads");
            let err = derived.table(&[derived.clone(), declared[1].clone()]).expect_err(text);
            assert!(err.contains(said), "{text}: {err}");
        }
    }

    #[test]
    fn a_table_comes_back_from_the_text_a_generated_parser_carries() {
        let table = measure();
        let text = serde_json::to_string(&table).expect("a table has a text");
        assert_eq!(serde_json::from_str::<TreeMeasure>(&text).expect("and comes back from it"), table);
    }
}
