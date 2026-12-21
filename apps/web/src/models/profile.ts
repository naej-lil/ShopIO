import { request } from './api';
import type { MeView } from './generated/MeView';
import type { PlanRequestView } from './generated/PlanRequestView';
import type { ProfileView } from './generated/ProfileView';
import type { SavedPlanView } from './generated/SavedPlanView';

export type { MeView, ProfileView, SavedPlanView };

export const fetchMe = () => request<MeView>('/api/me', { auth: true });

export const updateProfile = (profile: ProfileView) =>
  request<ProfileView>('/api/me/profile', {
    method: 'PUT',
    body: JSON.stringify(profile),
    auth: true,
  });

export const savePlan = (name: string, planRequest: PlanRequestView) =>
  request<SavedPlanView>('/api/me/plans', {
    method: 'POST',
    body: JSON.stringify({ name, request: planRequest }),
    auth: true,
  });

export const listPlans = () => request<SavedPlanView[]>('/api/me/plans', { auth: true });

export const fetchSavedPlan = (id: string) =>
  request<SavedPlanView>(`/api/me/plans/${encodeURIComponent(id)}`, { auth: true });
