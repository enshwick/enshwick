### Fixed

- Engine routes find the inventory transfer, base, building, chat, weather,
  map marker, survivor status, button, slider, toggle and dropdown entries
  on the client of game version 1326332, which reorders the code around
  them.
- `map.list` and `survivors.ui_map_values` follow the client's grown game
  context instead of keeping the previous build's offsets.
