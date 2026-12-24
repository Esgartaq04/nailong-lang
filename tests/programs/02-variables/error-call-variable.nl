nailong main() {
    // A variable hides the built-in of the same name.
    let print = 1
    print(2)   // expect error: 4:5: not a function
}
