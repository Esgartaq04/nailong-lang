nailong main() {
    print(false and 1 / 0 == 0)   // expect: false
    print(true or 1 / 0 == 0)     // expect: true
}
