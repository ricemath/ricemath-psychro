#!/usr/bin/env bash
# Compile public native interfaces, then replay the independent derivative table.
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p target/native-uncertain
lib="$PWD/target/release/libricemath_psychro_capi.a"
gfortran -c -std=f2008 -Wall -Wextra -Werror -J target/native-uncertain \
  -o target/native-uncertain/psychro.o fortran/src/ricemath_psychro.f90
gfortran -std=f2008 -Wall -Wextra -Werror -I target/native-uncertain \
  -o target/native-uncertain/fortran fortran/test/uncertain_driver.f90 \
  target/native-uncertain/psychro.o "$lib" -ldl -lpthread -lm
cobc -x -free -fstatic-call -Wall -I cobol/copy -o target/native-uncertain/cobol \
  cobol/test/uncertain_driver.cob "$lib" -ldl -lpthread -lm
node tests/native_uncertain.mjs
# Existing source programs compile and run against the overloaded interface.
gfortran -std=f2008 -I target/native-uncertain -o target/native-uncertain/plain-fortran \
  fortran/test/smoke.f90 target/native-uncertain/psychro.o "$lib" -ldl -lpthread -lm
target/native-uncertain/plain-fortran
cobc -x -free -fstatic-call -Wall -I cobol/copy -o target/native-uncertain/plain-cobol \
  cobol/test/smoke.cob "$lib" -ldl -lpthread -lm
target/native-uncertain/plain-cobol
cobc -x -free -fstatic-call -Wall -I cobol/copy -o target/native-uncertain/example-cobol \
  cobol/examples/uncertain.cob "$lib" -ldl -lpthread -lm
target/native-uncertain/example-cobol
