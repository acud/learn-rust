phase 0 answers:
1. Why should a library return a typed error enum instead of anyhow::Error?
Because that way we can transform recognized own-domain errors into proper flow control statements in pattern matching instead of having
to do error detection every time. It also puts the error contract into the API itself. Using anyhow error erases the domain specific context of the error.

2. What does #[non_exhaustive] do to your error enum, and when do you want it?
  - On the enum: forces downstream matchers to add a wildcard on the enum so that they catch errors gracefully
  - On a single variant: downstream users can't create the variant instance
  - On a struct: no struct literal construction downstream, and deconstructing needs the "..".

WHEN DO YOU WANT IT: on an enum - when you want to allow to add variants without them being breaking changes.
on the single variant - when you don't want to give downstream callers the ability to create the instance (error is losing its domain semantics)
on a struct - forcing callers to use constructors and create gracefully failing implementations (using "..")

3. What's the difference between a unit test in mod tests and a test in tests/, in terms of what each one can access?
The unit test has access to the entire module tree of the file it is in. it therefore can also do white-box testing.

in tests/ every file is a separate crate and can only see the exported members of a given crate that is being tested, which forces black box testing.


Step 1.1 answers:


1. Why can't a node be Node { left: Node, right: Node }?
because the compiler tries to determine the type's size at compile time, and recursive types cannot have a deterministic size at compile time because the type is of infinite size, that's why we use Box - to allocate the pointer to the type on the heap as an intermediate value, 
which would allow the compiler to resolve any recursive reference as a pointer.
Also, Option<Box<T>> is the same size in  memory like Box<T> because of the null pointer optimization - when option is None, it is just zeroes, when it is set - in this case the value in memory is just the pointer to the value (Box).


2. Which trait bound does K need, and why exactly that one and no more?
It needs Ord, because we want to know if the key that we compare against is < = > than the provided value. The other trait bounds for comparing provide us with semantics we don't need for this implementation.
PartialOrd allows for comparison between values that might not be comparable. For example, f64::NAN can still compare against another f64 (just returns false).
Also, it returns an option, because order is optional (f64::NAN), and in this case for a BST we don't know what to do with the value as it would never compare against anything else. we could also never retrieve the value potentially again.
Eq is not needed because it is a supertrait of Ord.

3. Write-up: the borrow-checker error you hit while writing iterative insert, what it said, and whether your code was wrong or the checker was too
conservative.

THE BORROW CHECKER WAS TOO CONSERVATIVE. although the code was definitely not making any usage that was incorrect with cur, it still broke the compile.

I hit the "first borrow used here, in later iteration of loop" E0499 (NLL problem case #3) while writing the insert.
I worked through it like this:
initially we had an as_mut() call in the first match, this caused that the reborrow was created before any of the match arms were entered. 
there was one loan being created before both match arms and therefore caused the problem due to the lifetime of the loan.
The problem was that we broke out of the loop while vv was live and that *cur was modified after the loop.
I went around it by matching directly on cur (the place itself) instead of creating intermediate references (as_mut) and then writing the logic that actually modifies the data in the right places.
That allowed the compiler to borrow mutably just when needed (when the match arms bind) instead of when the initial match case happened.
Polonius (the newer borrow checker implementation) would accept the original code.

NOTES 1.2:
1. why the test crashed and how you fixed it (use the linked-list comparison)
the test crashed on the 1mil case due to Box drop not being tail recursive, so the complier can't optimize the call.
i solved it by implementing a simple stack to which we pop the current node's children and allow the node to go out of scope gracefully without then triggering a recursive drop on the children, which for a degenerate tree overflows the stack.
2. what Option::take does at the memory level;
moves the value out of the place and leaves a None.
since an option's value is either a zero or the address of the value, then it just leaves a zero behind and takes ownership over the memory for the newly created variable.
3. which end of the Vec you pop from, whether it matters, and how big the Vec gets compared with the recursion depth;
a vec is a lifo stack. we pop and push from/to the tail. it matters because:
- if we remove from the head then the operation costs O(n). 
- pushing and popping from the tail means the ops cost O(1).
- because we pop from the tail, we traverse the tree on one side, causing the size of the vec to be d+1 at most before leaves start to get dropped
- if we would pop with a FIFO queue, it would mean we would essentially have to hold the entire bottom level of the tree before elements start dropping, so holding (n+1)/2 elements all at once (500k in the case of 1mil).
- for degenerate trees, both FIFO and LIFO peak at one element in the vec
- recursive drop needs all elements on the stack all at once, that's why we get a stack overflow.
4. the borrow-checker verdict on the go_left flag: one sentence on why the flag fixed it, and whether it was the checker's limit or your code;
this was needed because of cur2 - we tried to reborrow it when walking down, and then later take() from it, because the borrow checker ran into the same problem as before (the lifetime was taken to be the whole subsection where cur2 is alive till the point of the take())
this is again the borrow checker strictness we ran into before.
5. your numbers: O(n²) vs O(n log n), and the debug vs release timings, with your explanation of why release only gave you 2×.
- 100k entries took 24s, and time complexity based on measurements appeared to increase n^2 per doubling  in size. so 1mil = ~40m.
- the complexity for a balanced tree is O(n log n), so for 1mil entries that should be 4 orders of magnitudes less than the degenerate case.
- the --release allows the optimizer to do inlining, thus removing compute on branch picking, function calls, allows for values to stay in registers instead of moving to the stack, also there are overflow checks on integers. release removes most of the overhead and therefore allowing speedups up to x10.
- release cannot speed up waiting on memory - when handling large trees we need to wait on the main RAM to get the tree node, and the CPU cache constantly misses (this is pointer chasing, and the optimizer cannot help with that)

NOTES 1.3:
1. Why iter_mut was harder: overlapping &mut vs. shared refs that can overlap freely, and how splitting fixed it.
iter_mut is harder because the stack holds mutable borrows to multiple elements at the same time. this is possible with shared references but not with mutable ones. so if we would do it like in the other iterators
we would end up with multiple mutable borrows coming from the same loan of the tree (the first mutable borrow is the root, then the left node which comes from the root, etc). the borrowck does not allow this.
the borrowck does allow for splitting borrows, i.e. it allows to keep several mutable borrows over the different fields of a type - that's how we solved it (the stack there doesn't keep a borrow to the node but rather to the needed fields of the node)
2. What 'a ties together: the iterator, every item it yields, and one borrow of the tree, including the case where the iterator outlives no
   stored &Bst.
the added 'a lifetime allows us to tie together the lifetime of the tree itself with the iterator types (that borrow from the tree) with the  lifetime of the references, for example, in the case of the iter_mut() (when we return the mutable ref which is stored in the stack, the compiler knows that the tree must outlive it).
the iterator therefore cannot outlive the &Bst since it borrows from it. 
in the case of IntoIter, the iterator can and DOES outlive Bst, because after take() on the children, Bst turns into an empty shell and gets dropped after new() pulls the children into the local+stack. the lifetime annotation does not exist for IntoIter since it moves the value of Bst.
3. What breaks without it: dangling references from insert/remove while iterating, and items that outlive the tree.
without the lifetime, the compiler cannot know how long that references from the tree may live for. also, without the lifetime, because the struct stack type definition ties onto a reference, the compiler cannot elide the lifetime of the reference. it won't compile.
if we would tie the references lifetime to the &mut self on next(), we would get a lending iterator with only one alive item at a time, with no collect() (ring buffer, as an example).
since the two types are intertwined in terms of lifetimes, the 'a allows us to explicitly give the compiler the annotations of which types/fields depend on it.
if we would not have that, the iterator might keep dangling references to the tree, for example, keeping a reference to an item that was removed from the tree. by having the iterators borrow/consume the tree the compiler guarantees that the tree cannot be changed by another consumer at the same time, making sure we have memory safety.

NOTES 1.4:
When does RefCell panic, and why is that a runtime check instead of compile time?
RefCell panics when the rust borrowck rules are not followed for RefCell during runtime: any number of immutable borrows could be held simultaneously, and at most one mutable borrow, but never both.
borrow() will panic when there's a mutable borrow still held, borrow_mut() will panic if any other guard is still held, try_borrow() and try_borrow_mut() return a result instead of panicking.

RefCell allows us to do interior mutability, which moves the borrowck rules for that object to runtime instead of compile-time and introducing mutability on an otherwise immutable object (borrow_mut() takes &self, not &mut self).
The borrowck therefore cannot know that we are holding a mutable borrow to something, since we are borrowing from an immutable object. It still does its job to make sure guards don't outlive their RefCells.
However, since using RefCell essentially moves the enforcement of the pointer aliasing rules to runtime, we get additional cost - bugs appear as panics instead of compile-time errors, plus we get extra bookkeeping ops on the refcell every time we borrow, plus checks that the rules aren't violated.

Normally we could not even get into such an issue without RefCell, because the compiler would not even allow us to hold two mutable borrows to the same tree at the same time (a find() would need to take &mut self, which would force us to not keep two borrows alive at the same time)

- Why is Rc not Send?
because it uses non-atomic incrementing of the reference counter.

- What does that mean for phase 4?
that we need to use thread-safe (atomic) primitives for sharing references to objects across threads (Arc).
Arc is Send only if T: Send + Sync, son we would need a synchronization primitive (Mutex/RwLock) to synchronize the access to the content inside Arc.
The other issue is that because we're using Rc, Arc<Mutex<ParentTree>> isn't Send, because ParentTree isn't Send. so the implementation of the tree must change so that it can be Send for Arc.

NOTES 1.5:
- Box vs Rc/Weak vs arena: ergonomics, performance, safety.
Box gives us the most memory safety guarantees since all safety is guaranteed at compile time and there is no room for dangling references.
It is also the most costly in terms of performance - it needs a lot of pointer chasing every time it needs to fetch a node, which gets costly on degenerate tree inserts and lookups.
It is also the most awkward to write, at least with NLL, because the strictness of the compiler makes writing the iterators awkward and fragile.

Rc/Weak is the tradeoff - performace is about the same, probably slightly slower due to the Rc bookkeeping - it needs to do more operations every time we insert or find the successor, so expect some extra latency. In terms of memory performance my assumption is that it is very much comparable it terms of usage and pointer chasing latencies.
Its ergonomics are also comparable, although slightly easier to write, because most of the borrowck interaction is offloaded to runtime checks, causing the compile time to be more forgiving as we need to only deal with mutable borrows for the most of it, and handling Rcs is through an owned value. The tradeoff here is runtime panics and bugs that are harder to see at compile time.
So safety here is degraded comparing to Box, one would even say significantly.

arena:
probably the fastest of all, by a margin - the Vec that holders the NodeIds would probably be cached on the CPU cache quite quickly, causing lookups to amortize very quickly. inserts should also be cheap, since we're just pushing to the end of the vec every time. The vector's underlying memory grows exponentially, so at the bounderies when the vec needs to copy we pay the price.
in terms of ergonomics it is the nicest to work with - one works just with the NodeId slot identifiers. they don't point to memory on their own which makes the compiler easier to work with. the cost is Copy of the slot identifiers, and a maximum capacity that is enforced by the u32::MAX in this specific implementation - the tree has a max size.
the tradeoffs are in safety - a caller can panic when providing a wrong nodeid - there's no assurance at compile time that a requested element actually exists in the tree, this is in contrast to the other implementations.
- What you traded away, and what remove would cost.
compile time safety of the elements existing in the tree when requested.
a remove would further degrade safety, because then a caller could remove an existing node (and effectively change the order of the tree). this means that all existing NodeIds that were requested (by find/successor) are effectively invalidated at that moment and cannot be relied upon. there's no means to enforce this at compile time with an arena.
- Why rustc, petgraph and ECS engines prefer arenas.
i suppose that:
- it is easier and faster to allocate a large cotiguous block of memory than small Nodes every time
- it is faster to iterate
- copying/growing logic can be more customized, e.g. large vec growths can just spill over to a new vec instead of endlessly copying an existing one (which can get very expensive at large sizes)
- while safety is traded off in the current implementation, it can probably be improved with extra logic on top in more mature implementations
