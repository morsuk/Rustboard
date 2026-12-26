use crate::math::bounding_box::BoundingBox;
use crate::math::vector2::Vector2;

const MAX_ITEMS: usize = 12;
const MAX_DEPTH: u32 = 9;

struct Node {
    bounds: BoundingBox,
    items: Vec<(u32, BoundingBox)>,
    children: Option<[usize; 4]>,
}

pub struct QuadTree {
    nodes: Vec<Node>,
}

fn contains(outer: &BoundingBox, inner: &BoundingBox) -> bool {
    outer.x0 <= inner.x0 && outer.y0 <= inner.y0 && outer.x1 >= inner.x1 && outer.y1 >= inner.y1
}

impl QuadTree {
    pub fn build(entries: Vec<(u32, BoundingBox)>) -> QuadTree {
        let bounds = entries
            .iter()
            .map(|e| e.1)
            .reduce(|a, b| a.union(b))
            .unwrap_or(BoundingBox::from_values(0.0, 0.0, 1.0, 1.0))
            .inflate(Vector2::new(2.0, 2.0));
        let mut tree = QuadTree {
            nodes: vec![Node { bounds, items: Vec::new(), children: None }],
        };
        for entry in entries {
            tree.insert(entry);
        }
        tree
    }

    fn insert(&mut self, item: (u32, BoundingBox)) {
        let mut current = 0usize;
        let mut depth = 0u32;
        loop {
            if let Some(children) = self.nodes[current].children {
                let fitting = children.iter().copied().find(|c| contains(&self.nodes[*c].bounds, &item.1));
                match fitting {
                    Some(child) => {
                        current = child;
                        depth += 1;
                        continue;
                    }
                    None => {
                        self.nodes[current].items.push(item);
                        return;
                    }
                }
            }
            self.nodes[current].items.push(item);
            if self.nodes[current].items.len() > MAX_ITEMS && depth < MAX_DEPTH {
                self.split(current);
            }
            return;
        }
    }

    fn split(&mut self, node: usize) {
        let b = self.nodes[node].bounds;
        let c = b.center();
        let quadrants = [
            BoundingBox::from_values(b.x0, b.y0, c.x, c.y),
            BoundingBox::from_values(c.x, b.y0, b.x1, c.y),
            BoundingBox::from_values(b.x0, c.y, c.x, b.y1),
            BoundingBox::from_values(c.x, c.y, b.x1, b.y1),
        ];
        let first = self.nodes.len();
        for bounds in quadrants {
            self.nodes.push(Node { bounds, items: Vec::new(), children: None });
        }
        let children = [first, first + 1, first + 2, first + 3];
        self.nodes[node].children = Some(children);

        let items = std::mem::take(&mut self.nodes[node].items);
        for item in items {
            let target = children.iter().copied().find(|ch| contains(&self.nodes[*ch].bounds, &item.1));
            match target {
                Some(child) => self.nodes[child].items.push(item),
                None => self.nodes[node].items.push(item),
            }
        }
    }

    pub fn query(&self, rect: BoundingBox, out: &mut Vec<usize>) {
        self.query_node(0, rect, out);
    }

    fn query_node(&self, index: usize, rect: BoundingBox, out: &mut Vec<usize>) {
        let node = &self.nodes[index];
        if !node.bounds.intersects(rect) {
            return;
        }
        for (id, bounds) in &node.items {
            if bounds.intersects(rect) {
                out.push(*id as usize);
            }
        }
        if let Some(children) = node.children {
            for child in children {
                self.query_node(child, rect, out);
            }
        }
    }
}
