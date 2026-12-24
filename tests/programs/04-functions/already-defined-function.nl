nailong helper() {
    1
}

nailong helper() {   // expect error: 5:9: already defined
    2
}

nailong main() {
    print(helper())
}
