CREATE TABLE task
(
    id          uuid PRIMARY KEY,
    name        varchar(255) NOT NULL,
    description varchar(255),
    status      varchar(255), -- PENDING, IN_PROGRESS, COMPLETED, CANCELLED
    created_at  timestamp(6) NOT NULL,
    updated_at  timestamp(6),
    due_date    timestamp(6),
    created_by  uuid REFERENCES users (id)
);

CREATE INDEX task_created_by_idx ON task (created_by);
CREATE INDEX task_status_idx ON task (status);
CREATE INDEX task_name_idx ON task (name);
CREATE INDEX task_due_date_idx ON task (due_date);

CREATE TABLE sub_task
(
    id          uuid PRIMARY KEY,
    parent_task uuid REFERENCES task (id),
    child_task  uuid REFERENCES task (id)
);

CREATE INDEX sub_task_parent_task_idx ON sub_task (parent_task);

CREATE TABLE task_history
(
    id          uuid PRIMARY KEY,
    task_id     uuid REFERENCES task (id),
    created_at  timestamp(6) NOT NULL,
    description varchar(255)
);

CREATE INDEX task_history_task_id_idx ON task_history (task_id);

CREATE TABLE task_responsibility
(
    id      uuid PRIMARY KEY,
    task_id uuid REFERENCES task (id),
    user_id uuid REFERENCES users (id),
    status  varchar(255) -- PENDING, ACCEPTED, REJECTED
);

CREATE INDEX task_responsibility_user_id_idx ON task_responsibility (user_id);
CREATE INDEX task_responsibility_task_id_idx ON task_responsibility (task_id);
CREATE INDEX task_responsibility_status_idx ON task_responsibility (status);

CREATE TABLE chore
(
    id         uuid PRIMARY KEY,
    created_at timestamp(6) NOT NULL,
    updated_at timestamp(6),
    name       varchar(255) NOT NULL,
    description varchar(255)
);

CREATE INDEX chore_name_idx ON chore (name);
CREATE INDEX chore_description_idx ON chore (description);

CREATE TABLE shift
(
    id         uuid PRIMARY KEY,
    chore_id   uuid REFERENCES chore (id),
    user_id    uuid REFERENCES users (id),
    created_at timestamp(6) NOT NULL,
    updated_at timestamp(6),
    status     varchar(255), -- PENDING, ACCEPTED, REJECTED
    start_time timestamp(6),
    end_time   timestamp(6)
);
