nailong main() {
    print("before")   // expect: before
    print(%{1 => 2}(3))   // expect error: 3:11: not a function
}
