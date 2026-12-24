nailong main() {
    print(if false { 1 })   // expect: nil
    print(if true { 1 })    // expect: 1
    let x = if 1 == 2 { "never" }
    print(x)                // expect: nil
    if false { print("skipped") }
    print("done")           // expect: done
}
