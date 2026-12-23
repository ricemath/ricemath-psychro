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
mkdir -p target/native-uncertain/ada
(cd target/native-uncertain/ada
 nice -n 10 gnatmake -q -j4 -gnat2022 -gnata -I../../../ada/src \
   ../../../ada/tests/uncertain_driver.adb -o ../ada-driver -largs \
   -Wl,--whole-archive "$lib" -Wl,--no-whole-archive -ldl -lpthread -lm)
(cd target/native-uncertain/ada
 nice -n 10 gnatmake -q -j4 -gnat2022 -gnata -I../../../ada/src \
   ../../../ada/tests/uncertain_contract.adb -o ../ada-contract -largs \
   -Wl,--whole-archive "$lib" -Wl,--no-whole-archive -ldl -lpthread -lm)
target/native-uncertain/ada-contract
(cd target/native-uncertain/ada
 nice -n 10 gnatmake -q -j4 -gnat2022 -gnata -gnatVa -gnatVF -I../../../ada/src \
   ../../../ada/tests/nonfinite_uncertain.adb -o ../ada-nonfinite -largs \
   -Wl,--whole-archive "$lib" -Wl,--no-whole-archive -ldl -lpthread -lm)
target/native-uncertain/ada-nonfinite
gfortran -std=f2008 -I target/native-uncertain -o target/native-uncertain/fortran-contract \
  fortran/test/uncertain_contract.f90 target/native-uncertain/psychro.o "$lib" -ldl -lpthread -lm
target/native-uncertain/fortran-contract
cobc -x -free -fstatic-call -Wall -I cobol/copy -o target/native-uncertain/cobol-contract \
  cobol/test/uncertain_contract.cob "$lib" -ldl -lpthread -lm
target/native-uncertain/cobol-contract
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

(cd target/native-uncertain/ada
 nice -n 10 gnatmake -q -j4 -gnat2022 -gnata -I../../../ada/src -I../../../ada/examples \
   ../../../ada/examples/psychro_example.adb -o ../plain-ada)
target/native-uncertain/plain-ada
