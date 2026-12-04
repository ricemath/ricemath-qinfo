import { load } from "../../wasm/js/qinfo.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";

declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, fn: unknown): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};

export const registrations = {
  BLOCH_VECTOR: functions.bloch_vector,
  DENSITY_FROM_BLOCH: functions.density_from_bloch,
  PAULI_EXPECTATION: functions.pauli_expectation,
  GELL_MANN_VECTOR: functions.gell_mann_vector,
  DENSITY_FROM_GELL_MANN: functions.density_from_gell_mann,
  PAULI_CHANNEL_KRAUS: functions.pauli_channel_kraus,
  GENERALIZED_AMPLITUDE_DAMPING_KRAUS: functions.generalized_amplitude_damping_kraus,
  QUBIT_CHANNEL_KRAUS: functions.qubit_channel_kraus,
  APPLY_KRAUS: functions.apply_kraus,
  DEPOLARIZE: functions.depolarize,
  PROCESS_FIDELITY: functions.process_fidelity,
  AVERAGE_GATE_FIDELITY: functions.average_gate_fidelity,
  KRON: functions.kron,
  PARTIAL_TRACE: functions.partial_trace,
  PARTIAL_TRACE_MULTI: functions.partial_trace_multi,
  PERMUTE_SUBSYSTEMS: functions.permute_subsystems,
  HERMITIAN_EIGENVALUES: functions.hermitian_eigenvalues,
  HERMITIAN_EIGEN: functions.hermitian_eigen,
  PSD_SQRT: functions.psd_sqrt,
  CONCURRENCE_PURE: functions.concurrence_pure,
  I_CONCURRENCE: functions.i_concurrence,
  CONCURRENCE: functions.concurrence,
  ENTANGLEMENT_OF_FORMATION: functions.entanglement_of_formation,
  SHANNON_ENTROPY: functions.shannon_entropy,
  VON_NEUMANN_ENTROPY: functions.von_neumann_entropy,
  RENYI_ENTROPY: functions.renyi_entropy,
  RELATIVE_ENTROPY: functions.relative_entropy,
  CONDITIONAL_ENTROPY: functions.conditional_entropy,
  MUTUAL_INFORMATION: functions.mutual_information,
  FIDELITY: functions.fidelity,
  TRACE_DISTANCE: functions.trace_distance,
  BURES_DISTANCE: functions.bures_distance,
  HILBERT_SCHMIDT_DISTANCE: functions.hilbert_schmidt_distance,
  JENSEN_SHANNON_DIVERGENCE: functions.jensen_shannon_divergence,
  HAAR_STATE: functions.haar_state,
  HAAR_UNITARY: functions.haar_unitary,
  PARTIAL_TRANSPOSE: functions.partial_transpose,
  NEGATIVITY: functions.negativity,
  LOG_NEGATIVITY: functions.log_negativity,
  REALIGN: functions.realign,
  CCNR_NORM: functions.ccnr_norm,
  SUPEROPERATOR_FROM_CHOI: functions.superoperator_from_choi,
  CHOI_FROM_SUPEROPERATOR: functions.choi_from_superoperator,
  TRACE_PRESERVING_DEFECT: functions.trace_preserving_defect,
  UNITAL_DEFECT: functions.unital_defect,
  CHOI_FROM_KRAUS: functions.choi_from_kraus,
  SUPEROPERATOR_FROM_KRAUS: functions.superoperator_from_kraus,
  PTM_FROM_KRAUS: functions.ptm_from_kraus,
  KRAUS_FROM_CHOI: functions.kraus_from_choi,
  STINESPRING_FROM_KRAUS: functions.stinespring_from_kraus,
  KRAUS_FROM_STINESPRING: functions.kraus_from_stinespring,
  COMPLEMENTARY_CHANNEL: functions.complementary_channel,
  DENSITY_FROM_KET: functions.density_from_ket,
  PURITY: functions.purity,
};

Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("./ricemath_qinfo_wasm.wasm", import.meta.url));
  if (!response.ok) throw new Error(`QINFO module fetch failed: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  const codes = {
    "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
    "#N/A": CustomFunctions.ErrorCode.notAvailable,
    "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
  };
  setErrorFactory((code, message): Error => new CustomFunctions.Error(codes[code], message));
  for (const [id, fn] of Object.entries(registrations)) CustomFunctions.associate(id, fn);
});
