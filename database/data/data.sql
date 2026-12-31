create table player
(
    id          uuid not null
        primary key,
    name        varchar(255),
    lastname    varchar(255),
    team        varchar(255),
    nationality varchar(255)
);
