import { invoke } from "#platform";

import type { SpendingQueryRequest, SpendingQueryResponse } from "../types/semantic-report";

export function querySemanticSpending(
  request: SpendingQueryRequest,
): Promise<SpendingQueryResponse> {
  return invoke("query_semantic_spending", { request });
}
