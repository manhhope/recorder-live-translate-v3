// Chon phien ma popup Hoi AI se hoi (ADR-19, R-P3). Thuan TS de test bang `node --test`.
// Thu tu uu tien: phien duoc chi dinh ro (nut o man Ghi) > phien dang xem o man Phien > phien dang ghi >
// phien vua ghi > phien moi nhat trong danh sach. Khong co phien nao thi tra null (popup hien "ai.no.session").
export interface AskTargetInput {
  explicit?: string | null;
  viewing?: string | null;
  recording?: string | null;
  last?: string | null;
  newest?: string | null;
}

export function pickAskTarget(i: AskTargetInput): string | null {
  return i.explicit || i.viewing || i.recording || i.last || i.newest || null;
}
