perf stat -e cycles,instructions,L1-dcache-loads,L1-dcache-load-misses,cache-references,cache-misses \
  ./target/profiling/examples/physics

perf record -F 999 -g ./target/profiling/examples/physics
perf report --no-children
