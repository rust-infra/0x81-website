import type { ReactNode } from "react";

type PageHeaderProps = {
  title: string;
  description?: string;
  actions?: ReactNode;
  meta?: ReactNode;
};

export default function PageHeader({
  title,
  description,
  actions,
  meta,
}: PageHeaderProps) {
  return (
    <header className="page-head">
      <div className="page-head__copy">
        <div className="page-head__title-row">
          <h1 className="page-head__title">{title}</h1>
          {meta ? <div className="page-head__meta">{meta}</div> : null}
        </div>
        {description ? <p className="page-head__desc">{description}</p> : null}
      </div>
      {actions ? <div className="page-head__actions">{actions}</div> : null}
    </header>
  );
}
