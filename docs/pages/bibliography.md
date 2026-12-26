# Sources of the functions

Each work below is listed with the functions that use it and with what we know of it.
A work with the state "not read" is a gap: its functions stay in the open list.

## Title not recorded here; the work is named only by the Wikipedia article Humidex

- Key: `masterton1979` (report, 1979)
- Authors: Masterton, Richardson
- Checked: no
- Used by `humidex`: see-also; missing; not read

## NWS heat index page

- Key: `nws-heat-index` (web, n.d.)
- Authors: US National Weather Service
- Url: https://www.weather.gov/ama/heatindex
- Checked: no (src/comfort.rs says it was read via another copy on 2026-12-24)
- Used by `heat_index_f`: formula; heat-index equation in degF and the fit error of 1.3 degF; known through no author (n.d.), The copy of a web page that was read in place of the page itself (src/comfort.rs does not name it)

## NWS wind chill chart page

- Key: `nws-wind-chill` (web, n.d.)
- Authors: US National Weather Service
- Url: https://www.weather.gov/safety/cold-wind-chill-chart
- Checked: no (src/comfort.rs says it was read via another copy on 2026-12-24)
- Used by `wind_chill_c`: see-also; wind chill equation; known through no author (n.d.), The copy of a web page that was read in place of the page itself (src/comfort.rs does not name it)
- Used by `wind_chill_f`: formula; wind chill equation; known through no author (n.d.), The copy of a web page that was read in place of the page itself (src/comfort.rs does not name it)

## The copy of a web page that was read in place of the page itself (src/comfort.rs does not name it)

- Key: `unnamed-copy` (web, n.d.)
- Authors: none named
- Checked: no

## Heat index

- Key: `wikipedia-heat-index` (web, n.d.)
- Authors: Wikipedia contributors
- Container: Wikipedia, the free encyclopedia
- Checked: no (src/comfort.rs says it was read via another copy on 2026-12-24)
- Used by `heat_index_c`: constants; fitted range and the coefficients for degrees Celsius; known through no author (n.d.), The copy of a web page that was read in place of the page itself (src/comfort.rs does not name it)

## Humidex

- Key: `wikipedia-humidex` (web, n.d.)
- Authors: Wikipedia contributors
- Container: Wikipedia, the free encyclopedia
- Checked: no (src/comfort.rs says it was read via another copy on 2026-12-24)
- Used by `humidex`: formula; humidex equation; known through no author (n.d.), The copy of a web page that was read in place of the page itself (src/comfort.rs does not name it)
- Used by `humidex_band`: range; humidex bands; known through no author (n.d.), The copy of a web page that was read in place of the page itself (src/comfort.rs does not name it)
