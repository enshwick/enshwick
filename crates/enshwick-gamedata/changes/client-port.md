### Fixed

- Engine routes find every entry the loader uses on the client of game
  version 1326332, which reorders and inlines the code around the inventory
  transfer, base, building, chat, weather, map marker, survivor status,
  recipe menu, item slot, attribute row, text field, navigation and widget
  entries.
- `map.list` and `survivors.ui_map_values` follow the client's grown game
  context instead of keeping the previous build's offsets.
- The main menu's command posters for joining, passwords, sessions, worlds
  and play follow the client's renumbered commands, so a renumbered kind
  no longer posts another command.
- The menu action constructor is found by its code pattern, since the
  client inlines it into every routed caller.
