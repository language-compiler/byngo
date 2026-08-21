program BlockScopeLeakTest

function main() {
    if (true) {
        let inside = 42
    }

    print(inside)
}
