# The Nailong language

This is the big picture: what Nailong looks like, what it does, how it gets built, and where it will surprise or limit you.

**How settled is this?** Stage 1 is approved, and its [design doc](superpowers/specs/2026-12-24-stage-1-core-language-design.md) has the exact rules. If the two disagree, the design doc wins. Later stages get their own design when you reach them, so anything marked **(proposed)** can still change.

**Contents**

1. [What Nailong is](#1-what-nailong-is)
2. [What it looks like](#2-what-it-looks-like)
3. [What dragons do](#3-what-dragons-do)
4. [How it's built](#4-how-its-built)
5. [What each stage delivers](#5-what-each-stage-delivers)
6. [Quirks](#6-quirks)
7. [Limitations](#7-limitations)
8. [Questions to settle later](#8-questions-to-settle-later)

## 1. What Nailong is

Nailong is a programming language for writing programs that do many things at once. Its engine is written in Rust. It belongs to the same family as Erlang and Elixir.

A program is a family of **dragons**: small workers that run at the same time. Four rules define them:

1. **Everything runs in a dragon.** `main` is the first one.
2. **Dragons share nothing.** No dragon can read or change another's data.
3. **Dragons talk by messages.** Sending never waits. Receiving waits for a message that fits.
4. **Let it crash.** An error kills only the dragon that hit it. Its parent is told and decides what to do.

The project exists to teach its owner Rust and interpreter design. The goal at the end is a chat server, written in Nailong, that serves 1,000 people at once and survives a chat room crashing.

## 2. What it looks like

### The three signature keywords

| Keyword | What it does | Example |
| --- | --- | --- |
| `nailong` | Defines a function | `nailong greet(name) { ... }` |
| `baobaolong` | Starts a new dragon running a function, and gives you its address | `let c = baobaolong counter(0)` |
| `xiao qi` | Waits for a message and picks what to do with it | `xiao qi { :ping -> ... }` |

The ordinary keywords are `let`, `if`, `else`, `match`, `true`, `false`, `nil`, `and`, `or` and `not`.

### Hello, dragon

```
nailong main() {
    print("hello, dragon")
}
```

Save it as `hello.nl` and run `nailong run hello.nl`. Running `nailong` alone opens a prompt where you can try things out.

### Values

| Kind | Example |
| --- | --- |
| Integer (64-bit) | `42` |
| String | `"hi"` |
| Boolean | `true` |
| Nothing | `nil` |
| Atom, a name that stands for itself | `:ok` |
| List | `[1, 2, 3]` |
| Tuple, a fixed group | `(:ok, 42)` |
| Map | `%{"ana" => 31}` |
| Function | `nailong(x) { x + 1 }` |

Values never change. `put(ages, "bo", 7)` gives you a new map and leaves `ages` alone.

### Everything gives back a value

There is no `return`. A block's value is its last line, and `if` and `match` give back values too:

```
nailong size(n) {
    if n > 100 { "big" } else { "small" }
}
```

### Matching

`match` compares a value with patterns from top to bottom, and names in a pattern pick out the pieces:

```
match reply {
    (:ok, value)   -> print(value)
    (:error, why)  -> print("failed: " + why)
    _              -> print("no idea")
}
```

### Repeating things

There are no loops. A function calls itself instead:

```
nailong map(list, f) {
    match list {
        []      -> []
        [h | t] -> [f(h) | map(t, f)]
    }
}

nailong main() {
    let doubled = map([1, 2, 3], nailong(x) { x * 2 })
    print(doubled)   // [2, 4, 6]
}
```

`[h | t]` splits a list into its first item and the rest. Used as a value, it puts an item in front of a list.

## 3. What dragons do

This all arrives in stage 2 or later. Until then, dragon code is accepted, but running it gives the error `dragons arrive in stage 2`.

### Starting, sending, receiving

```
nailong counter(count) {
    xiao qi {
        (:add, n)    -> counter(count + n)
        (:get, from) -> {
            from <- count
            counter(count)
        }
    }
}

nailong main() {
    let c = baobaolong counter(0)
    c <- (:add, 5)
    c <- (:add, 2)
    c <- (:get, self())

    xiao qi {
        total -> print("total is " + str(total))   // total is 7
    }
}
```

The counter never changes a variable. It handles one message, then calls itself with the new count.

### Message rules

- A message that fits no pattern stays in the mailbox, and `xiao qi` moves on to the next one.
- Messages from one dragon to another arrive in the order they were sent. Messages from different dragons can mix in any order. **(proposed)**
- Sending to a dead dragon does nothing. **(proposed)**
- The program ends when `main` ends, even if other dragons are still running. **(proposed)**

### Giving up after a while (proposed syntax)

```
xiao qi {
    (:reply, value) -> value
    after 1000      -> :too_slow     // milliseconds
}
```

### Crashing and restarting (stage 6, proposed syntax)

When a dragon dies, its parent receives a message saying why. A supervisor is just a dragon that reacts to it:

```
nailong keep_alive(work) {
    baobaolong work()
    xiao qi {
        (:died, _, why) -> {
            print("restarting: " + str(why))
            keep_alive(work)
        }
    }
}
```

The standard supervisor will also need a limit on restarts, so a dragon that crashes instantly doesn't restart forever.

## 4. How it's built

### From file to running program

```mermaid
flowchart LR
    A[".nl file"] --> B["Lexer: words"]
    B --> C["Parser: syntax tree"]
    C --> D["Stages 1-2: walk the tree"]
    C --> E["Stage 3 on: compile to bytecode"]
    E --> F["Virtual machine"]
    F --> G["Stage 4 on: scheduler runs many dragons"]
```

- **The lexer** turns text into words. It reads `xiao qi` as one.
- **The parser** turns words into a tree that shows the program's structure.
- **The tree-walker** runs that tree directly. It's quick to build but slow, and it can't pause a dragon halfway through.
- **The virtual machine** replaces it in stage 3. It runs simple instructions one at a time, so it can stop after any of them.
- **The scheduler** uses that to give each dragon a short turn, then move to the next.

### Who builds what

You write the engine. Claude writes the test programs, test runner, CI and fuzzing, and explains things when asked. This is agreed for stage 1 and proposed for the rest.

### How it stays correct

- Every feature has `.nl` test programs that include their expected output. They only look at what the program prints, so the same tests check the tree-walker and the virtual machine.
- No Nailong program may crash the engine. Mistakes become errors with a file, line and column.
- CI runs the tests on Linux and Windows on every push.
- A stage ships when its checklist passes, not when it's perfect.

## 5. What each stage delivers

| Stage | What you can do afterwards | What gets built | Done when |
| --- | --- | --- | --- |
| **1. Core language** | Write ordinary programs and use the prompt | Lexer, parser, tree-walker, REPL | All test folders pass; the parser survives an hour of fuzzing |
| **2. Dragons on threads** | Start dragons, send messages, wait with a timeout | One system thread and one mailbox per dragon | The counter prints 7; 1,000 dragons run at once |
| **3. Bytecode VM** | Run the same programs faster, and let dragons run forever | Compiler, virtual machine, tail calls | `fib(30)` is 5× faster; a dragon that loops forever uses constant memory |
| **4. Green dragons** | Start 100,000 dragons | A scheduler on one thread, with fair turns | A message makes it around a ring of 100,000; a stuck dragon doesn't block the others |
| **5. Multi-core** | Use every core | Scheduler across threads | A heavy job is 3× faster on 4 cores; stress tests pass 1,000 times in a row |
| **6. Let it crash** | Recover from failures | Death messages, links, a supervisor | A supervisor restarts a crashed child automatically |
| **7. A heap per dragon** | Run for a long time without memory growing | Separate memory and garbage collection per dragon | Memory stays flat through 1,000,000 short-lived dragons; all `unsafe` code passes Miri |
| **8. Standard library** | Use files, timers and the network | Input and output that never blocks other dragons | The chat server handles 1,000 clients and survives a crashing room |
| **9. Tooling** | Hand Nailong to someone else | Installer, friendlier errors, editor extension | A newcomer runs hello world in under 5 minutes |
| **10. Stretch** | Not decided | Probably a type checker | You set this when you get there |

Stage 1 is the only one with a [detailed plan](superpowers/plans/2026-12-24-stage-1-core-language.md).

## 6. Quirks

These are on purpose, but they can surprise you.

**Reading and writing code**

- **`xiao qi` is two words.** They must be on the same line, with spaces or tabs between them.
- **`nailong` is both the language and the word for "function".**
- **Where you break a line matters.** Put the operator at the end of the line. This one is easy to get wrong, because the second version isn't an error:

  ```
  let a = 10 -
      3            // a is 7

  let b = 10
      - 3          // b is 10; this line is a separate -3
  ```

- **`else` must be on the same line as the `}` before it.**
- **`(5)` is just 5.** Tuples need at least two items.

**Values**

- **Only `true` and `false` count as true or false.** `if 1 { }` is an error.
- **Nothing converts by itself.** `"age: " + 7` is an error; write `"age: " + str(7)`.
- **Division drops the remainder.** `7 / 2` is 3 and `-7 / 2` is -3.
- **Numbers that get too big are an error.** They don't wrap around.
- **Functions can't be compared with each other.** `f == f` is an error.
- **`get` can't tell "missing" from "stored `nil`".** Both give `nil`.
- **Maps forget the order you added things.** They print sorted by key.

**Names and functions**

- **`let x = x + 1` makes a second `x`.** A closure that captured the first one still sees the old value.
- **A `let` function can't call itself.** Recursive functions must be at the top level.
- **A name in a pattern always captures.** `match 5 { x -> ... }` matches even if `x` is already 3. To compare with an existing variable, capture first, then use `if`.

**Dragons**

- **Output order can change between runs** when several dragons print.
- **An unmatched message waits forever.** It can also be picked up much later by a different `xiao qi`.
- **A mistyped atom fails silently.** If you send `:gte` instead of `:get`, nobody answers and the sender waits.

## 7. Limitations

### Temporary

| Limitation | Until |
| --- | --- |
| Dragon code gives an error | Stage 2 |
| Recursion has a depth limit, with at least 10,000 nested calls guaranteed. A loop written as recursion hits it, and so does a dragon handling many messages, like the counter above | Stage 3, for calls in the last position. Other deep recursion keeps a limit |
| Dragons are heavy: about 1,000, not 100,000 | Stage 4 |
| Dragon work doesn't spread efficiently over all cores | Stage 5 |
| A dragon can crash without its parent being told | Stage 6 |
| No reading files, keyboard input or network | Stage 8 |
| Few tools for text and maps: no splitting strings, and no listing a map's keys | Stage 8, or sooner if you miss them |

### Lasting, or with no plan to change

- **Slower than established languages.** Matching Erlang, Elixir or Go isn't a goal, and neither is compiling to machine code.
- **No decimal numbers or huge integers.** Both could be added later.
- **Mistakes in types appear only when that line runs,** unless stage 10 adds a type checker.
- **No loops, `return`, or changing a value in place.** These follow from the design.
- **No package manager.**
- **One machine only.** Dragons can't message another computer directly; they'd use the network like any program.
- **Mailboxes have no size limit.** A dragon that gets messages faster than it handles them keeps using more memory.
- **Dragons can wait for each other forever.** Sharing nothing prevents corrupted data, not two dragons each waiting for the other to speak.
- **The engine can still run out of memory.** That's the one failure it doesn't promise to turn into a Nailong error.

## 8. Questions to settle later

Writing this turned up some gaps in the original roadmap. None affects stage 1.

| Question | Settle by | Suggestion |
| --- | --- | --- |
| How do you wait for the reply to *your* request, when patterns can't compare with an existing variable? | Stage 2 | Add a way to match a variable's current value, as Elixir does with `^x` |
| Does the program end when `main` does? | Stage 2 | Yes; it's simple and predictable |
| What happens if every dragon is waiting and nothing can wake them? | Stage 4 | Stop with an error instead of hanging |
| Are parents told about every death, or only if they ask? The synopsis suggests both | Stage 6 | Tell every parent |
| Where does the supervisor live, if the standard library only comes in stage 8? | Stage 6 | Ship it inside the engine as Nailong code |
| How cheap are messages once each dragon has its own memory? The synopsis says they can be handed over freely, but separate heaps normally mean copying | Stage 7 | Copy them, and accept that big messages cost more |
| How does a program span several files? No stage covers this, and a chat server will want it | Before stage 8 | Add a small import feature to stage 8 |
