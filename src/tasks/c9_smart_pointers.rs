// This chapter is dedicated to the smart pointers: Box, Rc and RefCell.

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

// Box
// ================================================================================================

// ----- 1 --------------------------------------
// Implement a recursive `BinaryTreeNode` which have:
// - fields:
//   - `value: i32`
//   - `left_child: Option<BinaryTreeNode>`
//   - `right_child: Option<BinaryTreeNode>`
// - methods:
//   - `new(value: i32)`, which creates a note with provided value and without any children
//   - `with_children(value: i32, left_child: BinaryTreeNode, right_child: BinaryTreeNode)` which
//     creates a note using the provided values
//   - `sum(&self)` which computes the sum of all values in the tree
//
// Use `Box` if needed
pub struct BinaryTreeNode {
    value: i32,
    left_child: Option<Box<BinaryTreeNode>>,
    right_child: Option<Box<BinaryTreeNode>>,
}

impl BinaryTreeNode {
    pub fn new(value: i32) -> Self {
        BinaryTreeNode {
            value,
            left_child: None,
            right_child: None,
        }
    }

    pub fn with_children(value: i32, left: BinaryTreeNode, right: BinaryTreeNode) -> Self {
        BinaryTreeNode {
            value,
            left_child: Some(Box::new(left)),
            right_child: Some(Box::new(right)),
        }
    }

    pub fn sum(&self) -> i32 {
        self.value
            + self.left_child.as_ref().map(|n| n.sum()).unwrap_or(0)
            + self.right_child.as_ref().map(|n| n.sum()).unwrap_or(0)
    }
}

// IMPLEMENT HERE:

// Rc
// ================================================================================================

// ----- 2 --------------------------------------
// Implement a package dependency tree where multiple packages can depend on the same shared
// library.
//
// Implement the `Package` struct with `name: String` and `dependencies: Vec<Package>` fields.
// Implement methods:
// - `new(name: &str) -> Self` which creates a new package with provided name and without any
//   dependencies.
// - `with_dependencies(name: &str, dependencies: Vec<Package>) -> Self` which creates a new package
//   with provided name and dependencies.
// - `list_dependencies(package: Package) -> Vec<String>` which return a vector of all dependencies
//   of this package (including all recursive dependencies).
//
// Write a test which will reuse the created Packages in several other Packages as dependencies.
// Use `Rc` in the `Package` struct where needed to avoid deep clone.

// IMPLEMENT HERE:
#[derive(Clone)]
pub struct Package {
    name: String,
    dependencies: Vec<Rc<Package>>,
}

impl Package {
    pub fn new(name: &str) -> Self {
        Package {
            name: name.to_string(),
            dependencies: Vec::new(),
        }
    }

    pub fn with_dependencies(name: &str, dependencies: Vec<Rc<Package>>) -> Self {
        Package { name: name.to_string(), dependencies }
    }

    pub fn list_dependencies(package: Rc<Package>) -> Vec<String> {
        let mut result = Vec::new();
        let mut visited = HashSet::new();

        fn dfs(
            pkg: &Package,
            result: &mut Vec<String>,
            visited: &mut HashSet<String>,
        ) {
            for dep in &pkg.dependencies {
                if visited.insert(dep.name.clone()) {
                    result.push(dep.name.clone());
                    dfs(dep, result, visited);
                }
            }
        }

        dfs(&package, &mut result, &mut visited);
        result
    }
}

#[test]
fn test_list_dependencies() {
    // IMPLEMENT HERE:
    let lib_a = Rc::new(Package::new("libA"));
    let lib_b = Rc::new(Package::new("libB"));

    let shared_lib = Rc::new(Package::with_dependencies("shared", vec![lib_a.clone()]));

    let pkg1 = Rc::new(Package::with_dependencies("pkg1", vec![shared_lib.clone(), lib_b.clone()]));

    let pkg2 = Rc::new(Package::with_dependencies("pkg2", vec![shared_lib.clone()]));

    let deps1 = Package::list_dependencies(pkg1);
    let deps2 = Package::list_dependencies(pkg2);

    assert!(deps1.contains(&"shared".to_string()));
    assert!(deps1.contains(&"libA".to_string()));
    assert!(deps1.contains(&"libB".to_string()));

    assert!(deps2.contains(&"shared".to_string()));
    assert!(deps2.contains(&"libA".to_string()));

    assert!(!deps2.contains(&"libB".to_string()));
}

// RefCell
// ================================================================================================

// ----- 3 --------------------------------------
// Create a simple `SharedCounter` where multiple owners can increment its value without mutable
// reference.
//
// Implement `new() -> Self` constructor, `increment(&self)` and `get(&self) -> i32` methods.
// Use `RefCell` where needed.

// IMPLEMENT HERE:
pub struct SharedCounter {
    value: RefCell<i32>,
}

impl SharedCounter {
    pub fn new() -> Self {
        SharedCounter {
            value: RefCell::new(0),
        }
    }

    pub fn increment(&self) {
        *self.value.borrow_mut() += 1;
    }

    pub fn get(&self) -> i32 {
        *self.value.borrow()
    }
}
