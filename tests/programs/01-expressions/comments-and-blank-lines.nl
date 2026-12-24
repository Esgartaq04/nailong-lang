// A comment before main.

// Another, after a blank line.
nailong main() {   // after a brace

    // on its own line

    print(1)            // expect: 1


    print(6 / 2)        // expect: 3
    print(1 + // after an operator
        1)              // expect: 2
    print("// text")    // expect: // text
}

// A comment after main.
