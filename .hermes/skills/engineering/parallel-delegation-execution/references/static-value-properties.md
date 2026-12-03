# Static values must have properties

- **Every static value in an instruction file (brief, skill, plan file) must
  carry a property - a derivation path - so it is inferable at read/write time;
  a bare constant is uninferable the moment the tree moves.** Values "must have
  properties not just static values, that are un-inferable at read write time":
  versions -> read BINARY_VERSION at handshake time; ports -> the token listener
  port is a config property, read it live from the running proxy /
  aphrodite.toml ports; counts -> count from source; thresholds -> read the live
  [compression] value; tag examples -> pattern vX.Y.Z-rc.N, actual version read
  from BINARY_VERSION at tag time. ALGORITHM and MODULE-LOCATION claims are the
  same class: grep the source before repeating any, correct IN PLACE, never
  append 'UPDATE: actually...'.
