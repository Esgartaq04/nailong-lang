nailong main() {
    print(nil)        // expect: nil
    print(print(1))
    // expect: 1
    // expect: nil
}
