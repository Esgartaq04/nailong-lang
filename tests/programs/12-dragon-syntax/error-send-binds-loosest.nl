// Were `<-` any tighter, `shout` would run before the error.
nailong shout() {
    print("ran")
    true
}

nailong main() {
    print("before")   // expect: before
    not shout() or shout() and 1 + 1 == 2 <- shout()   // expect error: 9:43: dragons arrive in stage 2
}
