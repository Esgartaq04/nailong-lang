nailong main() {
    print(not true)                  // expect: false
    print(not 1 == 2)                // expect: true
    print(true and true)             // expect: true
    print(true and false)            // expect: false
    print(false or true)             // expect: true
    print(false or false)            // expect: false
    print(true or false and false)   // expect: true
    print(not false and false)       // expect: false
}
