// Different keys, or an earlier unequal value, so the functions are never compared.
nailong f() {
    1
}

nailong main() {
    print(%{1 => f, 2 => 0} == %{1 => f, 3 => 0})   // expect: false
    print(%{2 => f, 1 => 0} == %{2 => f, 1 => 9})   // expect: false
}
