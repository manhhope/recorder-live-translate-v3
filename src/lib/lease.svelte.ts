// Lease dich vu: ban chup moi nhat tu su kien `lease://changed`. Chi doc; moi quyet dinh nam o Rust.
import type { LeaseView } from "./api.ts";
import { EMPTY_LEASE } from "./lease.ts";

export const lease = $state({ view: { ...EMPTY_LEASE } as LeaseView });
export const onLeaseChanged = (v: LeaseView) => { lease.view = v; };
