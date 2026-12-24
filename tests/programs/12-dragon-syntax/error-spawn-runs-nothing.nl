// `baobaolong` is an operand, and fails before its arguments run.
nailong shout(x) {
    print("ran")
    1
}

nailong main() {
    print("before")   // expect: before
    baobaolong shout(shout(1)) + shout(2)   // expect error: 9:5: dragons arrive in stage 2
}
