use std::{cmp::Ordering, mem};

pub struct ArenaTree<K, V> {
    nodes: Vec<Node<K, V>>,
    free: Vec<NodeId>,
    root: Option<NodeId>,
}

impl<K, V> ArenaTree<K, V> {
    #[must_use]
    pub fn new() -> Self {
        Self {
            nodes: Vec::new(),
            free: Vec::new(),
            root: None,
        }
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.nodes.len() - self.free.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl<K, V> Default for ArenaTree<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K, V> ArenaTree<K, V> {
    fn get_node(&self, id: NodeId) -> &Node<K, V> {
        self.nodes
            .get(id.usize())
            .expect("requested node not in tree")
    }
    fn get_node_mut(&mut self, id: NodeId) -> &mut Node<K, V> {
        self.nodes
            .get_mut(id.usize())
            .expect("requested node not in tree")
    }

    #[must_use]
    /// Gets the key for the given `NodeId`
    ///
    /// # Panics
    ///
    /// Panics if the requested `NodeId` does not exist in the tree.
    pub fn get_key(&self, id: NodeId) -> &K {
        &self.get_node(id).key
    }

    #[must_use]
    /// Gets the value for the given `NodeId`
    ///
    /// # Panics
    ///
    /// Panics if the requested `NodeId` does not exist in the tree.  
    pub fn get_value(&self, id: NodeId) -> &V {
        &self.get_node(id).value
    }

    #[must_use]
    /// Returns the `NodeId` of the successor, if one exists.
    ///
    /// # Panics
    ///
    /// Panics if the requested `NodeId` does not exist in the tree.
    pub fn successor(&self, node: NodeId) -> Option<NodeId> {
        let mut cur = node;
        let node = self.get_node(cur);
        // if there's a right subtree, we go down and to the left
        if let Some(v) = node.right {
            cur = v;
            loop {
                let node = self.get_node(cur);
                if let Some(v) = node.left {
                    cur = v;
                    continue;
                }
                return Some(cur);
            }
        }
        let mut node_id = cur;
        cur = node.parent?; // if there's no parent, return None
        loop {
            let parent = self.get_node(cur);
            if parent.left == Some(node_id) {
                return Some(cur);
            }
            node_id = cur;
            cur = parent.parent?;
        }
    }

    #[must_use]
    /// Returns the `NodeId` of the node with the given key, if it exists.
    pub fn find(&self, key: &K) -> Option<NodeId>
    where
        K: Ord,
    {
        if self.nodes.is_empty() {
            return None;
        }
        if self.root.is_none() {
            return None;
        }
        let mut node_id = self.root.unwrap();
        loop {
            let cur = self.get_node(node_id);
            let ord = key.cmp(&cur.key);
            match ord {
                Ordering::Less => {
                    // go left
                    if let Some(id) = cur.left {
                        node_id = id;
                        continue;
                    }
                    return None;
                }
                Ordering::Equal => {
                    return Some(node_id);
                }
                Ordering::Greater => {
                    // go right
                    if let Some(id) = cur.right {
                        node_id = id;
                        continue;
                    }
                    return None;
                }
            }
        }
    }

    pub fn insert(&mut self, key: K, value: V) -> Option<V>
    where
        K: Ord,
    {
        if self.root.is_none() {
            self.nodes.push(Node::new(key, value, None));
            self.root = Some(NodeId::from_usize(self.nodes.len() - 1));
            return None;
        }
        let mut node_id = self.root.unwrap();

        let ord = loop {
            let cur = self.get_node(node_id);
            let ord = key.cmp(&cur.key);
            match ord {
                Ordering::Less => {
                    // go left
                    if let Some(id) = cur.left {
                        node_id = id;
                        continue;
                    }
                    break ord;
                }
                Ordering::Equal => {
                    break ord;
                }
                Ordering::Greater => {
                    // go right
                    if let Some(id) = cur.right {
                        node_id = id;
                        continue;
                    }
                    break ord;
                }
            }
        };
        match ord {
            Ordering::Less => {
                let node = Node::new(key, value, Some(node_id));
                self.nodes.push(node);
                let id = self.nodes.len() - 1;
                self.get_node_mut(node_id).left = Some(NodeId::from_usize(id));
                None
            }
            Ordering::Equal => Some(mem::replace(&mut self.get_node_mut(node_id).value, value)),
            Ordering::Greater => {
                let node = Node::new(key, value, Some(node_id));
                self.nodes.push(node);
                let id = self.nodes.len() - 1;
                self.get_node_mut(node_id).right = Some(NodeId::from_usize(id));
                None
            }
        }
    }

    pub fn remove(&mut self, node_id: NodeId) -> Option<V>
    where
        V: Clone + std::fmt::Debug,
        K: std::fmt::Debug,
    {
        let node = self.get_node(node_id);
        let return_val = node.value.clone();
        let is_root = node.parent.is_none();
        let (parent, successor) = match (node.left.clone(), node.right.clone()) {
            (None, None) => {
                let p = self.get_node(node_id).parent;
                (p, None)
            }

            (None, Some(successor)) | (Some(successor), None) => {
                let p = self.get_node(node_id).parent;
                (p, Some(successor))
            }
            (Some(l), Some(r)) => {
                let suc = self.successor(node_id);
                if let Some(suc) = suc {
                    let successor = self.get_node_mut(suc);
                    if suc == r {
                        successor.left = Some(l);
                    } else {
                        let right_subtree = successor.right.take();
                        successor.left = Some(l);
                        if suc != r {
                            successor.right = Some(r);
                        }

                        if let Some(parent_id) = successor.parent {
                            let parent = self.get_node_mut(parent_id);
                            if parent.left == Some(suc) {
                                parent.left = right_subtree;
                            } else {
                                parent.right = right_subtree;
                            }
                            if let Some(subtree) = right_subtree {
                                let child = self.get_node_mut(subtree);
                                child.parent = Some(parent_id);
                            }
                        }
                    }
                }
                let p = self.get_node(node_id).parent;
                (p, suc)
            }
        };
        // fix child backlinks
        if let Some(suc) = successor {
            let (l, r) = {
                let node = self.get_node(suc);
                (node.left, node.right)
            };
            if let Some(l) = l {
                let node = self.get_node_mut(l);
                node.parent = successor;
            }
            if let Some(r) = r {
                let node = self.get_node_mut(r);
                node.parent = successor;
            }
        }

        self.free.push(node_id);
        self.parent_replace_child(parent, node_id, successor);

        Some(return_val)
    }

    fn parent_replace_child(
        &mut self,
        parent: Option<NodeId>,
        node: NodeId,
        successor: Option<NodeId>,
    ) {
        match parent {
            Some(p) => {
                {
                    let parent = self.get_node_mut(p);
                    if parent.left == Some(node) {
                        parent.left = successor;
                    } else if parent.right == Some(node) {
                        parent.right = successor;
                    } else {
                        panic!("malformed tree")
                    }
                };
                if let Some(s) = successor {
                    self.get_node_mut(s).parent = Some(p);
                }
            }

            None => {
                if let Some(id) = successor {
                    self.get_node_mut(id).parent = None;
                }
                self.root = successor;
            }
        };
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct NodeId(u32);

impl NodeId {
    #[must_use]
    fn from_usize(val: usize) -> Self {
        NodeId(u32::try_from(val).expect("arena full: more than u32::MAX nodes"))
    }
    #[must_use]
    fn usize(self) -> usize {
        self.0 as usize
    }
}

#[derive(Debug)]
struct Node<K, V> {
    key: K,
    value: V,
    parent: Option<NodeId>,
    left: Option<NodeId>,
    right: Option<NodeId>,
}

impl<K, V> Node<K, V> {
    fn new(key: K, value: V, parent: Option<NodeId>) -> Self {
        Self {
            key,
            value,
            parent,
            left: None,
            right: None,
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn basic_insert() {
        // covers:
        // - empty tree
        // - length checks
        // - inserts few elements
        // - non existing element lookups
        let mut tree = ArenaTree::new();

        assert!(tree.find(&0).is_none());
        assert!(tree.insert(10, 10).is_none());
        assert_eq!(tree.len(), 1);
        assert!(tree.insert(10, 10).is_some());
        assert_eq!(tree.len(), 1);
        assert_eq!(tree.find(&10).unwrap(), NodeId(0));
        assert!(tree.insert(20, 20).is_none());
        assert_eq!(tree.len(), 2);
        assert_eq!(tree.find(&20).unwrap(), NodeId(1));
        assert!(tree.insert(20, 30).is_some());

        assert!(tree.find(&40).is_none());
    }

    #[test]
    fn get_mix() {
        let mut v: ArenaTree<String, String> = ArenaTree::new();
        let mut tups = [
            ("key", "value"),
            ("key111", "valuexxx"),
            ("kex", "vaxx"),
            ("kfs", "vxy"),
        ];
        for item in tups {
            v.insert(item.0.to_string(), item.1.to_string());
        }
        assert_eq!(v.len(), 4);
        tups.reverse();
        for item in tups {
            let node = v.find(&item.0.to_string()).unwrap();
            assert_eq!(v.get_value(node), &item.1.to_string());
        }
    }

    #[test]
    fn successor_simple() {
        let mut v = ArenaTree::new();
        v.insert(10, "value".to_string());
        v.insert(5, "value".to_string());
        v.insert(15, "value".to_string());
        let node = v.find(&5).unwrap();
        let suc = v.successor(node);
        assert!(suc.is_some());
        assert_eq!(suc.unwrap(), NodeId(0));
        assert_eq!(v.get_key(suc.unwrap()), &10);
    }

    #[test]
    fn no_successor_simple() {
        let mut v = ArenaTree::new();
        v.insert(10, "value".to_string());
        v.insert(15, "value".to_string());
        let node = v.find(&15).unwrap();
        let suc = v.successor(node);
        assert!(suc.is_none());
    }

    #[test]
    fn successor_complex() {
        let mut v = ArenaTree::new();
        v.insert(30, "value".to_string());
        v.insert(20, "value".to_string());
        v.insert(25, "value".to_string());
        v.insert(28, "value".to_string());
        let node = v.find(&28).unwrap();
        let suc = v.successor(node);
        assert_eq!(v.get_key(suc.unwrap()), &30);
        v.insert(27, "value".to_string());
        let node = v.find(&27).unwrap();
        let suc = v.successor(node);
        assert!(suc.is_some());
        assert_eq!(v.get_key(suc.unwrap()), &28);
        v.insert(29, "value".to_string());
        let node = v.find(&29).unwrap();
        let suc = v.successor(node);
        assert_eq!(v.get_key(suc.unwrap()), &30);
    }

    #[test]
    fn successor_bushy_tree() {
        let mut v = ArenaTree::new();
        let mut keys = vec![50, 30, 70, 20, 40, 60, 80, 35, 65];
        for key in &keys {
            v.insert(*key, "val".to_string());
        }
        let mut results = vec![20];
        let mut node = v.find(&20).unwrap();
        while let Some(succesor) = v.successor(node) {
            results.push(*v.get_key(succesor));
            node = succesor;
        }
        keys.sort_unstable();
        assert_eq!(keys, results);
    }

    #[test]
    fn single_node_no_successor() {
        let mut v = ArenaTree::new();
        v.insert(1, "value".to_string());
        assert!(v.successor(v.find(&1).unwrap()).is_none());
    }

    #[test]
    fn descending_insert() {
        let mut v = ArenaTree::new();
        let mut cmp = vec![];
        for i in 1..1000 {
            v.insert(1000 - i, 1000 - i);
            cmp.push(i);
        }
        let mut res = vec![1];
        let mut node = v.find(&1).unwrap();
        while let Some(suc) = v.successor(node) {
            res.push(*v.get_value(suc));
            node = suc;
        }
        assert_eq!(cmp, res);
    }
    #[test]
    fn ascending_insert() {
        let mut v = ArenaTree::new();
        let mut cmp = vec![];
        for i in 1..1000 {
            v.insert(i, i);
            cmp.push(i);
        }
        let mut res = vec![1];
        let mut node = v.find(&1).unwrap();
        while let Some(suc) = v.successor(node) {
            res.push(*v.get_value(suc));
            node = suc;
        }
        assert_eq!(cmp, res);
    }

    #[test]
    fn test_remove() {
        let mut v = ArenaTree::new();
        v.insert(10, 10);
        v.insert(5, 5);
        v.insert(15, 15);
        let node = v.find(&5).unwrap();
        assert_eq!(v.remove(node).unwrap(), 5);
        assert_eq!(v.len(), 2);
    }

    #[test]
    fn remove_three_nodes() {
        let mut v: ArenaTree<i16, String> = ArenaTree::new();
        assert_eq!(v.insert(10, "value".to_string()), None);
        assert_eq!(v.insert(5, "value".to_string()), None);
        assert_eq!(v.insert(15, "value".to_string()), None);
        assert_eq!(v.remove(NodeId(1)), Some("value".to_string()));
        //assert!(!v.contains_key(&5));
        //assert!(v.contains_key(&10));
        //assert!(v.contains_key(&15));
        assert_eq!(v.len(), 2);
    }

    #[test]
    fn remove_child_with_left_subtree() {
        let mut v: ArenaTree<i16, String> = ArenaTree::new();
        assert_eq!(v.insert(10, "value".to_string()), None);
        assert_eq!(v.insert(5, "value".to_string()), None);
        assert_eq!(v.insert(15, "value".to_string()), None);
        assert_eq!(v.insert(4, "value".to_string()), None);
        assert_eq!(v.insert(3, "value".to_string()), None);
        assert_eq!(v.remove(NodeId(1)), Some("value".to_string()));
        assert!(v.find(&5).is_none());
        for i in [10, 15, 4, 3] {
            assert!(v.find(&i).is_some());
        }

        assert_eq!(v.len(), 4);
    }

    #[test]
    fn remove_child_simple() {
        let mut v: ArenaTree<i16, String> = ArenaTree::new();
        assert_eq!(v.insert(5, "value".to_string()), None);
        assert_eq!(v.insert(3, "value".to_string()), None);
        assert_eq!(v.insert(8, "value".to_string()), None);
        assert_eq!(v.remove(NodeId(0)), Some("value".to_string()));
        assert!(v.find(&5).is_none());
        for i in [3, 8] {
            assert!(v.find(&i).is_some());
        }

        assert_eq!(v.len(), 2);
    }
    #[test]
    fn remove_child_simple_more() {
        let mut v: ArenaTree<i16, String> = ArenaTree::new();
        assert_eq!(v.insert(5, "value".to_string()), None);
        assert_eq!(v.insert(3, "value".to_string()), None);
        assert_eq!(v.insert(8, "value".to_string()), None);
        assert_eq!(v.insert(4, "value".to_string()), None);
        assert_eq!(v.insert(2, "value".to_string()), None);
        assert_eq!(v.insert(7, "value".to_string()), None);
        assert_eq!(v.insert(9, "value".to_string()), None);
        assert_eq!(v.remove(NodeId(0)), Some("value".to_string()));
        assert!(v.find(&5).is_none());

        for i in [3, 8, 4, 2, 7, 9] {
            let id = v.find(&i);
            assert!(id.is_some());
        }

        for i in [3, 8, 4, 2, 7] {
            let id = v.find(&i);
            assert!(v.successor(id.unwrap()).is_some());
        }

        assert_eq!(v.len(), 6);
    }
    #[test]
    fn remove_child_with_right_subtree() {
        let mut v: ArenaTree<i16, String> = ArenaTree::new();
        assert_eq!(v.insert(10, "value".to_string()), None);
        assert_eq!(v.insert(5, "value".to_string()), None);
        assert_eq!(v.insert(15, "value".to_string()), None);
        assert_eq!(v.insert(6, "value".to_string()), None);
        assert_eq!(v.insert(7, "value".to_string()), None);
        assert_eq!(v.remove(NodeId(1)), Some("value".to_string()));
        assert!(v.find(&5).is_none());
        for i in [10, 15, 6, 7] {
            assert!(v.find(&i).is_some());
        }

        assert_eq!(v.len(), 4);
    }

    #[test]
    fn remove_traverse_1() {
        let mut v: ArenaTree<i32, i32> = ArenaTree::new();
        _ = [5, 3, 8, 4, 2, 7, 9].map(|i| v.insert(i.clone(), i));
        v.remove(v.find(&5).unwrap());
        let mut node = v.find(&2).unwrap();
        let mut results = vec![2];
        let mut i = 0;
        while let Some(n) = v.successor(node) {
            dbg!(&n);
            i += 1;
            if i >= 6 {
                break;
            }
            results.push(v.get_node(n).key);
            node = n;
        }
        assert_eq!(results, [2, 3, 4, 7, 8, 9]);
    }

    #[test]
    fn remove_traverse_2() {
        let mut v: ArenaTree<i32, i32> = ArenaTree::new();
        _ = [10, 5, 20, 25].map(|i| v.insert(i.clone(), i));
        v.remove(v.find(&10).unwrap());
        let mut node = v.find(&5).unwrap();
        let mut results = vec![5];
        let mut i = 0;
        while let Some(n) = v.successor(node) {
            dbg!(&n);
            i += 1;
            if i >= 3 {
                break;
            }
            results.push(v.get_node(n).key);
            node = n;
        }
        assert_eq!(results, [5, 20, 25]);
    }

    #[test]
    fn remove_traverse_3() {
        let mut v: ArenaTree<i32, i32> = ArenaTree::new();
        _ = [50, 30, 70, 20, 40, 45].map(|i| v.insert(i.clone(), i));
        v.remove(v.find(&30).unwrap());
        let mut node = v.find(&20).unwrap();
        let mut results = vec![20];
        let mut i = 0;
        while let Some(n) = v.successor(node) {
            dbg!(&n);
            i += 1;
            if i >= 6 {
                break;
            }
            results.push(v.get_node(n).key);
            node = n;
        }
        assert_eq!(results, [20, 40, 45, 50, 70]);
    }

    #[test]
    fn remove_single() {
        let mut v: ArenaTree<i32, i32> = ArenaTree::new();
        v.insert(1, 1);
        v.remove(NodeId(0));
        assert!(v.find(&1).is_none());
        v.insert(2, 2);
    }
}
