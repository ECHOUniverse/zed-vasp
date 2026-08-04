; CONTCAR highlighting for Zed.
; CONTCAR shares the POSCAR grammar (see config.toml), so this query file
; mirrors languages/poscar/highlights.scm.

(comment_line) @comment
(comment) @comment

(scaling_factor (number) @number)

(lattice_vector (number) @number)

(species_line (symbol) @type)

(counts_line (count) @number)

(selective_dynamics) @keyword
(coordinate_mode) @keyword

(coordinate_line (number) @number)

(coordinate_line (flag) @boolean)
