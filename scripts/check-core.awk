# Input: cargo tree --prefix depth --format '{p}' rooted at hub-core.
# Cargo prints the depth immediately before the package name.
function fail(message) {
    print message > "/dev/stderr"
    failed = 1
    exit 1
}

{
    if (!match($1, /^[0-9]+/) || RLENGTH == length($1))
        fail("Invalid core dependency row: " $0)
    depth = substr($1, 1, RLENGTH) + 0
    name = substr($1, RLENGTH + 1)
    if (NR == 1 && (depth != 0 || name != "hub-core"))
        fail("Expected hub-core as the graph root")
    if (NR > 1 && (depth == 0 || depth > previous + 1))
        fail("Invalid core dependency depth: " $0)
    previous = depth
    path[depth] = name
    if (name == "hubby" || name ~ /^tauri($|-)/) {
        chain = path[0]
        for (i = 1; i <= depth; i++)
            chain = chain " -> " path[i]
        fail("Forbidden desktop dependency: " chain)
    }
}

END {
    if (!failed && !NR)
        fail("Empty core dependency graph")
}
