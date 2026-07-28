import { scValToNative } from '@stellar/stellar-sdk';
import { Server } from '@stellar/stellar-sdk/rpc';
import {
  SOROBAN_RPC_URL,
  SPLIT_BILL_CONTRACT_ID,
} from './contract-config';

export type SplitzyContractEvent = {
  id: string;
  name: string;
  ledger: number;
  txHash: string;
};

export type ContractEventPage = {
  cursor: string;
  events: SplitzyContractEvent[];
};

export async function fetchSplitzyEvents(
  cursor?: string
): Promise<ContractEventPage> {
  if (!SPLIT_BILL_CONTRACT_ID) {
    return { cursor: cursor ?? '', events: [] };
  }

  const server = new Server(SOROBAN_RPC_URL);
  const request = cursor
    ? {
        cursor,
        filters: [{ type: 'contract' as const, contractIds: [SPLIT_BILL_CONTRACT_ID] }],
        limit: 100,
      }
    : {
        startLedger: Math.max(1, (await server.getLatestLedger()).sequence - 1_000),
        filters: [{ type: 'contract' as const, contractIds: [SPLIT_BILL_CONTRACT_ID] }],
        limit: 100,
      };
  const response = await server.getEvents(request);

  return {
    cursor: response.cursor,
    events: response.events.map((event) => ({
      id: event.id,
      name: String(scValToNative(event.topic[0]) ?? 'contract_event'),
      ledger: event.ledger,
      txHash: event.txHash,
    })),
  };
}
