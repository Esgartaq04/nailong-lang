// A `let` inside the condition's own block ends with that block.
nailong main() {
    if if true {
        let x = 1
        x == 1
    } {
        print("body")   // expect: body
        print(x)        // expect error: 8:15: undefined name
    }
}
