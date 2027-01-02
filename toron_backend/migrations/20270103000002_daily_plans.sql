-- The planning of one local day by its user (doc/DATA_MODEL.md#dailyplan). The id is derived
-- from the owner and the day, so that devices planning the same day offline share one row.

CREATE TABLE daily_plans (
    id uuid PRIMARY KEY,
    owner_id uuid NOT NULL REFERENCES users (id),
    day date NOT NULL,
    triaged_at timestamptz,
    created_at timestamptz NOT NULL,
    updated_at timestamptz NOT NULL,
    CONSTRAINT daily_plans_one_per_day UNIQUE (owner_id, day),
    CONSTRAINT daily_plans_updated_after_created CHECK (updated_at >= created_at)
);

ALTER PUBLICATION powersync ADD TABLE daily_plans;
