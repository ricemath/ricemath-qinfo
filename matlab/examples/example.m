% EXAMPLE  Density matrices, entropy, channels, distance, and an error.
% Copyright (c) 2026 Kevin J. Rice
rho = ricemath.qinfo.density_from_ket(2, [1; 0]);
fprintf('density: %.12g %.12g %.12g %.12g\n', real(rho));
entropy_bits = ricemath.qinfo.von_neumann_entropy(eye(2) / 2);
fprintf('entropy (bits): %.12g\n', entropy_bits);
mixed = ricemath.qinfo.depolarize(2, 1, rho);
fprintf('depolarized: %.12g %.12g %.12g %.12g\n', real(mixed));
distance = ricemath.qinfo.trace_distance(rho, mixed);
fprintf('trace distance: %.12g\n', distance);
vector = ricemath.qinfo.bloch_vector(single(diag([1 0])));
fprintf('Bloch (single): %.12g %.12g %.12g\n', vector);
[unused, err] = ricemath.qinfo.purity(NaN(2));
fprintf('purity error: %.12g %s %s\n', err.code, err.kind_name, err.field);
