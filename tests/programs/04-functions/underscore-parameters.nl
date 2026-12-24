nailong third(_, _, c) { c }

nailong ignore(_) { "ignored" }

nailong main() {
    print(third(1, 2, 3))   // expect: 3
    print(ignore(99))       // expect: ignored
}
