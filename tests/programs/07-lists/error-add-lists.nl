nailong main() {
    print("before")   // expect: before
    print([1] + [2])   // expect error: 3:15: type error
}
