import { request } from './api';
import type { HealthView } from './generated/HealthView';

export type { HealthView };

export function fetchHealth(): Promise<HealthView> {
  return request<HealthView>('/api/health', { method: 'GET' });
}
