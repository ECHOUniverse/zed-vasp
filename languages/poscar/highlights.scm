; POSCAR highlighting for Zed (tree-sitter-vasp-poscar)
; Also used for CONTCAR (same grammar).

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
