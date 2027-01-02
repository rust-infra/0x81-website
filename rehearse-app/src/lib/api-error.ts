export class ApiError extends Error {
  status: number;
  reason?: string;
  details?: Record<string, unknown>;
  errCode?: number;

  constructor(
    status: number,
    message: string,
    reason?: string,
    details?: Record<string, unknown>,
    errCode?: number
  ) {
    super(message);
    this.name = 'ApiError';
    this.status = status;
    this.reason = reason;
    this.details = details;
    this.errCode = errCode;
  }
}
