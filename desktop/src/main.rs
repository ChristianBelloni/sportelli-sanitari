use std::rc::Rc;

use shared::models::{AreaClinica, Inadempimento, Priorita, VisitaEsame};
use slint::{ModelRc, VecModel};

slint::include_modules!();

fn setup_contstants(constants: Constants<'_>) {
    constants.set_inad(ModelRc::new(Rc::new(VecModel::from(
        Inadempimento::list()
            .iter()
            .map(ToString::to_string)
            .map(From::from)
            .collect::<Vec<_>>(),
    ))));

    constants.set_area_clinica(ModelRc::new(Rc::new(VecModel::from(
        AreaClinica::list()
            .iter()
            .map(ToString::to_string)
            .map(From::from)
            .collect::<Vec<_>>(),
    ))));

    constants.set_visita_esame(ModelRc::new(Rc::new(VecModel::from(
        VisitaEsame::list()
            .iter()
            .map(ToString::to_string)
            .map(From::from)
            .collect::<Vec<_>>(),
    ))));

    constants.set_priorita(ModelRc::new(Rc::new(VecModel::from(
        Priorita::list()
            .iter()
            .map(ToString::to_string)
            .map(From::from)
            .collect::<Vec<_>>(),
    ))));
}

pub fn main() {
    let window = MainWindow::new().unwrap();
    let constants = window.global::<Constants>();

    setup_contstants(constants);

    window.run().unwrap();
}
