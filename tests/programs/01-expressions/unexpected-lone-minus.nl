// A `-` with no value before it is not a binary operator, so its line does not continue.
// expect error: 4:6: unexpected
nailong main() {
    -
    1
}
