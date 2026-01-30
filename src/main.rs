//! Makepad Badger - Create custom Makepad badges

use makepad_widgets::*;

/// Badge shape options
#[derive(Clone, Copy, Debug, PartialEq, Default)]
enum BadgeShape {
    Button,
    #[default]
    OvalBullet,
}

/// Badge color presets
#[derive(Clone, Copy, Debug, PartialEq, Default)]
enum BadgeColor {
    #[default]
    Blue,
    Navy,
    Indigo,
    Purple,
    Green,
    Yellow,
    BlueToNavy,
    NavyToBlue,
    BlueToPurple,
    PurpleToBlue,
    BlueToGreen,
    GreenToBlue,
    BlueToYellow,
    YellowToBlue,
    NavyToPurple,
    PurpleToNavy,
    PurpleToGreen,
    GreenToPurple,
    PurpleToYellow,
    YellowToPurple,
    GreenToYellow,
    YellowToGreen,
}

impl BadgeColor {
    // Returns (is_gradient, color1, color2)
    fn colors(&self) -> (bool, (f32, f32, f32), (f32, f32, f32)) {
        match self {
            BadgeColor::Blue => (false, (0.23, 0.51, 0.96), (0.23, 0.51, 0.96)),
            BadgeColor::Navy => (false, (0.118, 0.227, 0.541), (0.118, 0.227, 0.541)),
            BadgeColor::Indigo => (false, (0.39, 0.40, 0.95), (0.39, 0.40, 0.95)),
            BadgeColor::Purple => (false, (0.66, 0.33, 0.97), (0.66, 0.33, 0.97)),
            BadgeColor::Green => (false, (0.13, 0.77, 0.37), (0.13, 0.77, 0.37)),
            BadgeColor::Yellow => (false, (0.918, 0.702, 0.031), (0.918, 0.702, 0.031)),
            BadgeColor::BlueToNavy => (true, (0.23, 0.51, 0.96), (0.118, 0.227, 0.541)),
            BadgeColor::NavyToBlue => (true, (0.118, 0.227, 0.541), (0.23, 0.51, 0.96)),
            BadgeColor::BlueToPurple => (true, (0.23, 0.51, 0.96), (0.66, 0.33, 0.97)),
            BadgeColor::PurpleToBlue => (true, (0.66, 0.33, 0.97), (0.23, 0.51, 0.96)),
            BadgeColor::BlueToGreen => (true, (0.23, 0.51, 0.96), (0.13, 0.77, 0.37)),
            BadgeColor::GreenToBlue => (true, (0.13, 0.77, 0.37), (0.23, 0.51, 0.96)),
            BadgeColor::BlueToYellow => (true, (0.23, 0.51, 0.96), (0.918, 0.702, 0.031)),
            BadgeColor::YellowToBlue => (true, (0.918, 0.702, 0.031), (0.23, 0.51, 0.96)),
            BadgeColor::NavyToPurple => (true, (0.118, 0.227, 0.541), (0.66, 0.33, 0.97)),
            BadgeColor::PurpleToNavy => (true, (0.66, 0.33, 0.97), (0.118, 0.227, 0.541)),
            BadgeColor::PurpleToGreen => (true, (0.66, 0.33, 0.97), (0.13, 0.77, 0.37)),
            BadgeColor::GreenToPurple => (true, (0.13, 0.77, 0.37), (0.66, 0.33, 0.97)),
            BadgeColor::PurpleToYellow => (true, (0.66, 0.33, 0.97), (0.918, 0.702, 0.031)),
            BadgeColor::YellowToPurple => (true, (0.918, 0.702, 0.031), (0.66, 0.33, 0.97)),
            BadgeColor::GreenToYellow => (true, (0.13, 0.77, 0.37), (0.918, 0.702, 0.031)),
            BadgeColor::YellowToGreen => (true, (0.918, 0.702, 0.031), (0.13, 0.77, 0.37)),
        }
    }

    fn all() -> &'static [BadgeColor] {
        &[
            BadgeColor::Blue, BadgeColor::Navy, BadgeColor::Indigo,
            BadgeColor::Purple, BadgeColor::Green, BadgeColor::Yellow,
            BadgeColor::BlueToNavy, BadgeColor::NavyToBlue,
            BadgeColor::BlueToPurple, BadgeColor::PurpleToBlue,
            BadgeColor::BlueToGreen, BadgeColor::GreenToBlue,
            BadgeColor::BlueToYellow, BadgeColor::YellowToBlue,
            BadgeColor::NavyToPurple, BadgeColor::PurpleToNavy,
            BadgeColor::PurpleToGreen, BadgeColor::GreenToPurple,
            BadgeColor::PurpleToYellow, BadgeColor::YellowToPurple,
            BadgeColor::GreenToYellow, BadgeColor::YellowToGreen,
        ]
    }

    fn id_str(&self) -> &'static str {
        match self {
            BadgeColor::Blue => "blue",
            BadgeColor::Navy => "navy",
            BadgeColor::Indigo => "indigo",
            BadgeColor::Purple => "purple",
            BadgeColor::Green => "green",
            BadgeColor::Yellow => "yellow",
            BadgeColor::BlueToNavy => "blue_to_navy",
            BadgeColor::NavyToBlue => "navy_to_blue",
            BadgeColor::BlueToPurple => "blue_to_purple",
            BadgeColor::PurpleToBlue => "purple_to_blue",
            BadgeColor::BlueToGreen => "blue_to_green",
            BadgeColor::GreenToBlue => "green_to_blue",
            BadgeColor::BlueToYellow => "blue_to_yellow",
            BadgeColor::YellowToBlue => "yellow_to_blue",
            BadgeColor::NavyToPurple => "navy_to_purple",
            BadgeColor::PurpleToNavy => "purple_to_navy",
            BadgeColor::PurpleToGreen => "purple_to_green",
            BadgeColor::GreenToPurple => "green_to_purple",
            BadgeColor::PurpleToYellow => "purple_to_yellow",
            BadgeColor::YellowToPurple => "yellow_to_purple",
            BadgeColor::GreenToYellow => "green_to_yellow",
            BadgeColor::YellowToGreen => "yellow_to_green",
        }
    }

    fn uses_dark_text(&self) -> bool {
        matches!(self, BadgeColor::Yellow | BadgeColor::YellowToGreen | BadgeColor::GreenToYellow)
    }
}

live_design! {
    use link::theme::*;
    use link::shaders::*;
    use link::widgets::*;

    MAKEPAD_LOGO = dep("crate://self/resources/logo_makepad.svg")

    // Base color button with parameterized colors
    ColorBtn = <View> {
        width: 44, height: 44
        cursor: Hand
        show_bg: true
        draw_bg: {
            instance selected: 0.0
            instance hover: 0.0
            instance color_r: 0.5
            instance color_g: 0.5
            instance color_b: 0.5
            instance color2_r: 0.5
            instance color2_g: 0.5
            instance color2_b: 0.5
            instance is_gradient: 0.0
            fn pixel(self) -> vec4 {
                let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                let cx = self.rect_size.x * 0.5;
                let cy = self.rect_size.y * 0.5;
                let c1 = vec4(self.color_r, self.color_g, self.color_b, 1.0);
                let c2 = vec4(self.color2_r, self.color2_g, self.color2_b, 1.0);
                let color = mix(c1, c2, self.pos.x * self.is_gradient);
                sdf.circle(cx, cy, 20.0);
                sdf.stroke(vec4(color.x, color.y, color.z, self.selected * 0.9), 2.5);
                sdf.circle(cx, cy, mix(14.0, 16.0, self.hover));
                sdf.fill(color);
                return sdf.result;
            }
        }
    }

    // Shape buttons
    ShapeBtnButton = <View> {
        width: 60, height: 32
        cursor: Hand
        show_bg: true
        draw_bg: {
            instance selected: 0.0
            instance hover: 0.0
            fn pixel(self) -> vec4 {
                let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                sdf.box(0., 0., self.rect_size.x, self.rect_size.y, 6.0);
                sdf.stroke(mix(vec4(0.7, 0.7, 0.7, 0.3), vec4(0.23, 0.51, 0.96, 0.9), self.selected), 2.0);
                let inset = 6.0;
                sdf.box(inset, inset, self.rect_size.x - inset * 2.0, self.rect_size.y - inset * 2.0, 4.0);
                sdf.fill(mix(vec4(0.5, 0.5, 0.55, 1.0), vec4(0.6, 0.6, 0.65, 1.0), self.hover));
                return sdf.result;
            }
        }
    }

    ShapeBtnOval = <View> {
        width: 60, height: 32
        cursor: Hand
        show_bg: true
        draw_bg: {
            instance selected: 0.0
            instance hover: 0.0
            fn pixel(self) -> vec4 {
                let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                sdf.box(0., 0., self.rect_size.x, self.rect_size.y, 6.0);
                sdf.stroke(mix(vec4(0.7, 0.7, 0.7, 0.3), vec4(0.23, 0.51, 0.96, 0.9), self.selected), 2.0);
                let inset = 6.0;
                let inner_h = self.rect_size.y - inset * 2.0;
                let inner_w = self.rect_size.x - inset * 2.0;
                let r = inner_h * 0.5;
                let base = mix(vec4(0.5, 0.5, 0.55, 1.0), vec4(0.6, 0.6, 0.65, 1.0), self.hover);
                let cy = inset + r;
                sdf.circle(inset + r, cy, r);
                sdf.fill(base);
                sdf.rect(inset + r, inset, inner_w - inner_h, inner_h);
                sdf.fill(base);
                sdf.circle(inset + inner_w - r, cy, r);
                sdf.fill(base);
                return sdf.result;
            }
        }
    }

    // Badge preview with parameterized colors
    BadgePreview = <View> {
        width: Fit, height: Fit
        padding: {left: 16, right: 16, top: 8, bottom: 8}
        flow: Right
        spacing: 4
        align: {y: 0.5}
        show_bg: true
        draw_bg: {
            instance border_radius: 6.0
            instance pill_shape: 0.0
            instance color_r: 0.23
            instance color_g: 0.51
            instance color_b: 0.96
            instance color2_r: 0.23
            instance color2_g: 0.51
            instance color2_b: 0.96
            instance is_gradient: 0.0
            fn pixel(self) -> vec4 {
                let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                let w = self.rect_size.x;
                let h = self.rect_size.y;
                let c1 = vec4(self.color_r, self.color_g, self.color_b, 1.0);
                let c2 = vec4(self.color2_r, self.color2_g, self.color2_b, 1.0);
                let color = mix(c1, c2, self.pos.x * self.is_gradient);
                if self.pill_shape > 0.5 {
                    let r = h * 0.5;
                    sdf.circle(r, h * 0.5, r);
                    sdf.fill(color);
                    sdf.rect(r, 0.0, w - h, h);
                    sdf.fill(color);
                    sdf.circle(w - r, h * 0.5, r);
                    sdf.fill(color);
                } else {
                    sdf.box(0., 0., w, h, self.border_radius);
                    sdf.fill(color);
                }
                return sdf.result;
            }
        }
        badge_text = <Label> {
            width: Fit, height: Fit
            text: "Powered by"
            draw_text: {
                instance text_color_r: 1.0
                instance text_color_g: 1.0
                instance text_color_b: 1.0
                text_style: <THEME_FONT_REGULAR>{ font_size: 14.0 }
                fn get_color(self) -> vec4 {
                    return vec4(self.text_color_r, self.text_color_g, self.text_color_b, 1.0);
                }
            }
        }
        badge_icon = <Icon> {
            draw_icon: { svg_file: (MAKEPAD_LOGO) }
            icon_walk: { width: 110, height: 16 }
        }
    }

    // Badge Maker screen
    pub BadgeMakerScreen = {{BadgeMakerScreen}} {
        width: Fill, height: Fill
        flow: Down
        show_bg: true
        draw_bg: {
            fn pixel(self) -> vec4 {
                return vec4(0.96, 0.97, 0.98, 1.0);
            }
        }

        content = <View> {
            width: Fill, height: Fill
            flow: Down
            padding: {left: 20, right: 20, top: 10, bottom: 10}

            card = <View> {
                width: Fill, height: Fit
                flow: Down
                spacing: 16
                padding: 16
                show_bg: true
                draw_bg: {
                    fn pixel(self) -> vec4 {
                        let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                        sdf.box(0., 0., self.rect_size.x, self.rect_size.y, 12.0);
                        sdf.fill(vec4(1.0, 1.0, 1.0, 1.0));
                        sdf.stroke(vec4(0.90, 0.91, 0.93, 1.0), 1.0);
                        return sdf.result;
                    }
                }

                // Text input section
                input_section = <View> {
                    width: Fill, height: Fit
                    flow: Down
                    spacing: 8

                    <Label> {
                        text: "Badge Text"
                        draw_text: {
                            text_style: <THEME_FONT_BOLD>{ font_size: 13.0 }
                            fn get_color(self) -> vec4 { return vec4(0.30, 0.31, 0.33, 1.0); }
                        }
                    }

                    badge_input = <TextInput> {
                        width: Fill, height: 44
                        text: "Powered by"
                        draw_bg: {
                            fn pixel(self) -> vec4 {
                                let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                                sdf.box(0., 0., self.rect_size.x, self.rect_size.y, 6.0);
                                sdf.fill(vec4(0.88, 0.89, 0.91, 1.0));
                                sdf.stroke(vec4(0.78, 0.79, 0.82, 1.0), 1.0);
                                return sdf.result;
                            }
                        }
                        draw_text: {
                            text_style: <THEME_FONT_REGULAR>{ font_size: 14.0 }
                            fn get_color(self) -> vec4 { return vec4(0.11, 0.11, 0.13, 1.0); }
                        }
                    }
                }

                // Color selection
                color_section = <View> {
                    width: Fill, height: Fit
                    flow: Down
                    spacing: 12

                    <Label> {
                        text: "Badge Color"
                        draw_text: {
                            text_style: <THEME_FONT_BOLD>{ font_size: 13.0 }
                            fn get_color(self) -> vec4 { return vec4(0.30, 0.31, 0.33, 1.0); }
                        }
                    }

                    color_buttons = <View> {
                        width: Fill, height: Fit
                        flow: RightWrap
                        spacing: 6
                        // All 22 color buttons using the parameterized ColorBtn
                        blue = <ColorBtn> { draw_bg: { selected: 1.0, color_r: 0.23, color_g: 0.51, color_b: 0.96, color2_r: 0.23, color2_g: 0.51, color2_b: 0.96 } }
                        navy = <ColorBtn> { draw_bg: { color_r: 0.118, color_g: 0.227, color_b: 0.541, color2_r: 0.118, color2_g: 0.227, color2_b: 0.541 } }
                        indigo = <ColorBtn> { draw_bg: { color_r: 0.39, color_g: 0.40, color_b: 0.95, color2_r: 0.39, color2_g: 0.40, color2_b: 0.95 } }
                        purple = <ColorBtn> { draw_bg: { color_r: 0.66, color_g: 0.33, color_b: 0.97, color2_r: 0.66, color2_g: 0.33, color2_b: 0.97 } }
                        green = <ColorBtn> { draw_bg: { color_r: 0.13, color_g: 0.77, color_b: 0.37, color2_r: 0.13, color2_g: 0.77, color2_b: 0.37 } }
                        yellow = <ColorBtn> { draw_bg: { color_r: 0.918, color_g: 0.702, color_b: 0.031, color2_r: 0.918, color2_g: 0.702, color2_b: 0.031 } }
                        blue_to_navy = <ColorBtn> { draw_bg: { is_gradient: 1.0, color_r: 0.23, color_g: 0.51, color_b: 0.96, color2_r: 0.118, color2_g: 0.227, color2_b: 0.541 } }
                        navy_to_blue = <ColorBtn> { draw_bg: { is_gradient: 1.0, color_r: 0.118, color_g: 0.227, color_b: 0.541, color2_r: 0.23, color2_g: 0.51, color2_b: 0.96 } }
                        blue_to_purple = <ColorBtn> { draw_bg: { is_gradient: 1.0, color_r: 0.23, color_g: 0.51, color_b: 0.96, color2_r: 0.66, color2_g: 0.33, color2_b: 0.97 } }
                        purple_to_blue = <ColorBtn> { draw_bg: { is_gradient: 1.0, color_r: 0.66, color_g: 0.33, color_b: 0.97, color2_r: 0.23, color2_g: 0.51, color2_b: 0.96 } }
                        blue_to_green = <ColorBtn> { draw_bg: { is_gradient: 1.0, color_r: 0.23, color_g: 0.51, color_b: 0.96, color2_r: 0.13, color2_g: 0.77, color2_b: 0.37 } }
                        green_to_blue = <ColorBtn> { draw_bg: { is_gradient: 1.0, color_r: 0.13, color_g: 0.77, color_b: 0.37, color2_r: 0.23, color2_g: 0.51, color2_b: 0.96 } }
                        blue_to_yellow = <ColorBtn> { draw_bg: { is_gradient: 1.0, color_r: 0.23, color_g: 0.51, color_b: 0.96, color2_r: 0.918, color2_g: 0.702, color2_b: 0.031 } }
                        yellow_to_blue = <ColorBtn> { draw_bg: { is_gradient: 1.0, color_r: 0.918, color_g: 0.702, color_b: 0.031, color2_r: 0.23, color2_g: 0.51, color2_b: 0.96 } }
                        navy_to_purple = <ColorBtn> { draw_bg: { is_gradient: 1.0, color_r: 0.118, color_g: 0.227, color_b: 0.541, color2_r: 0.66, color2_g: 0.33, color2_b: 0.97 } }
                        purple_to_navy = <ColorBtn> { draw_bg: { is_gradient: 1.0, color_r: 0.66, color_g: 0.33, color_b: 0.97, color2_r: 0.118, color2_g: 0.227, color2_b: 0.541 } }
                        purple_to_green = <ColorBtn> { draw_bg: { is_gradient: 1.0, color_r: 0.66, color_g: 0.33, color_b: 0.97, color2_r: 0.13, color2_g: 0.77, color2_b: 0.37 } }
                        green_to_purple = <ColorBtn> { draw_bg: { is_gradient: 1.0, color_r: 0.13, color_g: 0.77, color_b: 0.37, color2_r: 0.66, color2_g: 0.33, color2_b: 0.97 } }
                        purple_to_yellow = <ColorBtn> { draw_bg: { is_gradient: 1.0, color_r: 0.66, color_g: 0.33, color_b: 0.97, color2_r: 0.918, color2_g: 0.702, color2_b: 0.031 } }
                        yellow_to_purple = <ColorBtn> { draw_bg: { is_gradient: 1.0, color_r: 0.918, color_g: 0.702, color_b: 0.031, color2_r: 0.66, color2_g: 0.33, color2_b: 0.97 } }
                        green_to_yellow = <ColorBtn> { draw_bg: { is_gradient: 1.0, color_r: 0.13, color_g: 0.77, color_b: 0.37, color2_r: 0.918, color2_g: 0.702, color2_b: 0.031 } }
                        yellow_to_green = <ColorBtn> { draw_bg: { is_gradient: 1.0, color_r: 0.918, color_g: 0.702, color_b: 0.031, color2_r: 0.13, color2_g: 0.77, color2_b: 0.37 } }
                    }
                }

                // Shape selection
                shape_section = <View> {
                    width: Fill, height: Fit
                    flow: Right
                    spacing: 12
                    align: {y: 0.5}

                    <Label> {
                        text: "Badge Shape"
                        draw_text: {
                            text_style: <THEME_FONT_BOLD>{ font_size: 13.0 }
                            fn get_color(self) -> vec4 { return vec4(0.30, 0.31, 0.33, 1.0); }
                        }
                    }

                    shape_buttons = <View> {
                        width: Fit, height: Fit
                        flow: Right
                        spacing: 8
                        shape_oval = <ShapeBtnOval> { draw_bg: { selected: 1.0 } }
                        shape_button = <ShapeBtnButton> {}
                    }
                }

                // Size control
                size_section = <View> {
                    width: Fill, height: Fit
                    flow: Down
                    spacing: 12

                    size_label_row = <View> {
                        width: Fill, height: Fit
                        flow: Right
                        spacing: 8
                        align: {y: 0.5}

                        <Label> {
                            text: "Badge Size"
                            draw_text: {
                                text_style: <THEME_FONT_BOLD>{ font_size: 13.0 }
                                fn get_color(self) -> vec4 { return vec4(0.30, 0.31, 0.33, 1.0); }
                            }
                        }

                        size_value = <Label> {
                            text: "120%"
                            draw_text: {
                                text_style: <THEME_FONT_REGULAR>{ font_size: 12.0 }
                                fn get_color(self) -> vec4 { return vec4(0.45, 0.46, 0.49, 1.0); }
                            }
                        }
                    }

                    size_slider = <Slider> {
                        width: Fill, height: 32
                        min: 0.5
                        max: 2.5
                        step: 0.1
                    }
                }

                // Preview
                preview_section = <View> {
                    width: Fill, height: Fit
                    flow: Down
                    spacing: 12

                    <Label> {
                        text: "Preview"
                        draw_text: {
                            text_style: <THEME_FONT_BOLD>{ font_size: 13.0 }
                            fn get_color(self) -> vec4 { return vec4(0.30, 0.31, 0.33, 1.0); }
                        }
                    }

                    preview_container = <View> {
                        width: Fill, height: 150
                        align: {x: 0.5, y: 0.5}
                        show_bg: true
                        draw_bg: {
                            fn pixel(self) -> vec4 {
                                let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                                sdf.box(0., 0., self.rect_size.x, self.rect_size.y, 8.0);
                                let checker_size = 10.0;
                                let checker = mod(floor(self.pos.x * self.rect_size.x / checker_size) + floor(self.pos.y * self.rect_size.y / checker_size), 2.0);
                                sdf.fill(mix(vec4(0.95, 0.95, 0.96, 1.0), vec4(0.90, 0.90, 0.92, 1.0), checker));
                                return sdf.result;
                            }
                        }
                        badge_preview = <BadgePreview> {}
                    }
                }

                // Export button
                export_section = <View> {
                    width: Fill, height: Fit

                    export_btn = <Button> {
                        width: Fill, height: 44
                        text: "Export Badge"
                        draw_bg: {
                            instance hover: 0.0
                            instance pressed: 0.0
                            fn pixel(self) -> vec4 {
                                let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                                let w = self.rect_size.x;
                                let h = self.rect_size.y;
                                let r = h * 0.5;
                                let base = vec4(0.23, 0.51, 0.96, 1.0);
                                let hover_color = mix(base, vec4(0.28, 0.56, 0.98, 1.0), self.hover);
                                let final_color = mix(hover_color, vec4(0.18, 0.43, 0.80, 1.0), self.pressed);
                                sdf.circle(r, r, r);
                                sdf.fill(final_color);
                                sdf.rect(r, 0.0, w - h, h);
                                sdf.fill(final_color);
                                sdf.circle(w - r, r, r);
                                sdf.fill(final_color);
                                return sdf.result;
                            }
                        }
                        draw_text: {
                            text_style: <THEME_FONT_REGULAR>{ font_size: 14.0 }
                            fn get_color(self) -> vec4 { return vec4(1.0, 1.0, 1.0, 1.0); }
                        }
                    }
                }
            }
        }
    }

    // Main App (must come after BadgeMakerScreen)
    App = {{App}} {
        ui: <Root> {
            main_window = <Window> {
                window: { title: "Makepad Badger" }
                body = <BadgeMakerScreen> {}
            }
        }
    }
}

#[derive(Live, LiveHook)]
pub struct App {
    #[live] ui: WidgetRef,
}

impl LiveRegister for App {
    fn live_register(cx: &mut Cx) {
        makepad_widgets::live_design(cx);
    }
}

impl AppMain for App {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event) {
        self.ui.handle_event(cx, event, &mut Scope::empty());
    }
}

impl MatchEvent for App {}

#[derive(Live, Widget)]
pub struct BadgeMakerScreen {
    #[deref] view: View,
    #[rust] selected_color: BadgeColor,
    #[rust] selected_shape: BadgeShape,
    #[rust] badge_size: f64,
}

impl LiveHook for BadgeMakerScreen {
    fn after_new_from_doc(&mut self, cx: &mut Cx) {
        self.badge_size = 1.2;
        self.view.slider(ids!(content.card.size_section.size_slider)).set_value(cx, 1.2);
        self.update_size_label(cx);
        self.update_preview(cx);
        self.view.redraw(cx);
    }
}

impl Widget for BadgeMakerScreen {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        self.view.handle_event(cx, event, scope);

        // Handle color button interactions
        for color in BadgeColor::all() {
            let btn_id = LiveId::from_str(color.id_str());
            let path = &[id!(content), id!(card), id!(color_section), id!(color_buttons), btn_id];
            self.handle_color_btn(cx, event, path, *color);
        }

        // Handle shape button interactions
        self.handle_shape_btn(cx, event, &[id!(content), id!(card), id!(shape_section), id!(shape_buttons), id!(shape_oval)], BadgeShape::OvalBullet);
        self.handle_shape_btn(cx, event, &[id!(content), id!(card), id!(shape_section), id!(shape_buttons), id!(shape_button)], BadgeShape::Button);

        let actions = match event {
            Event::Actions(actions) => actions.as_slice(),
            _ => return,
        };

        // Handle text input changes
        if self.view.text_input(ids!(content.card.input_section.badge_input)).changed(actions).is_some() {
            let text_input = self.view.text_input(ids!(content.card.input_section.badge_input));
            let text = text_input.text();
            if text.len() > 60 {
                let truncated: String = text.chars().take(50).collect();
                text_input.set_text(cx, &truncated);
            }
            self.update_preview(cx);
        }

        // Handle size slider
        if let Some(val) = self.view.slider(ids!(content.card.size_section.size_slider)).value() {
            if (val - self.badge_size).abs() > 0.01 {
                self.badge_size = val;
                self.update_size_label(cx);
                self.update_preview(cx);
            }
        }

        // Handle export button
        if self.view.button(ids!(content.card.export_section.export_btn)).clicked(actions) {
            self.export_badge();
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        self.view.draw_walk(cx, scope, walk)
    }
}

impl BadgeMakerScreen {
    fn handle_color_btn(&mut self, cx: &mut Cx, event: &Event, path: &[LiveId], color: BadgeColor) {
        let btn = self.view.view(path);
        match event.hits(cx, btn.area()) {
            Hit::FingerHoverIn(_) => {
                btn.apply_over(cx, live!{ draw_bg: { hover: 1.0 } });
                self.view.redraw(cx);
            }
            Hit::FingerHoverOut(_) => {
                btn.apply_over(cx, live!{ draw_bg: { hover: 0.0 } });
                self.view.redraw(cx);
            }
            Hit::FingerUp(_) => {
                self.select_color(cx, color);
            }
            _ => {}
        }
    }

    fn handle_shape_btn(&mut self, cx: &mut Cx, event: &Event, path: &[LiveId], shape: BadgeShape) {
        let btn = self.view.view(path);
        match event.hits(cx, btn.area()) {
            Hit::FingerHoverIn(_) => {
                btn.apply_over(cx, live!{ draw_bg: { hover: 1.0 } });
                self.view.redraw(cx);
            }
            Hit::FingerHoverOut(_) => {
                btn.apply_over(cx, live!{ draw_bg: { hover: 0.0 } });
                self.view.redraw(cx);
            }
            Hit::FingerUp(_) => {
                self.select_shape(cx, shape);
            }
            _ => {}
        }
    }

    fn select_color(&mut self, cx: &mut Cx, color: BadgeColor) {
        self.selected_color = color;
        // Update all button selection states
        for c in BadgeColor::all() {
            let btn_id = LiveId::from_str(c.id_str());
            let path = &[id!(content), id!(card), id!(color_section), id!(color_buttons), btn_id];
            let selected = if *c == color { 1.0 } else { 0.0 };
            self.view.view(path).apply_over(cx, live!{ draw_bg: { selected: (selected) } });
        }
        self.update_preview(cx);
    }

    fn select_shape(&mut self, cx: &mut Cx, shape: BadgeShape) {
        self.selected_shape = shape;
        let oval_sel = if shape == BadgeShape::OvalBullet { 1.0 } else { 0.0 };
        let btn_sel = if shape == BadgeShape::Button { 1.0 } else { 0.0 };
        self.view.view(ids!(content.card.shape_section.shape_buttons.shape_oval)).apply_over(cx, live!{ draw_bg: { selected: (oval_sel) } });
        self.view.view(ids!(content.card.shape_section.shape_buttons.shape_button)).apply_over(cx, live!{ draw_bg: { selected: (btn_sel) } });
        self.update_preview(cx);
    }

    fn update_size_label(&mut self, cx: &mut Cx) {
        let pct = (self.badge_size * 100.0) as i32;
        self.view.label(ids!(content.card.size_section.size_label_row.size_value)).set_text(cx, &format!("{}%", pct));
    }

    fn update_preview(&mut self, cx: &mut Cx) {
        let text = self.view.text_input(ids!(content.card.input_section.badge_input)).text();
        let (is_gradient, c1, c2) = self.selected_color.colors();

        let padding_h = 16.0 * self.badge_size;
        let padding_v = 8.0 * self.badge_size;
        let font_size = 14.0 * self.badge_size;
        let icon_width = 110.0 * self.badge_size;
        let icon_height = 16.0 * self.badge_size;
        let spacing = 8.0 * self.badge_size;
        let total_height = padding_v * 2.0 + font_size.max(icon_height);

        let (border_radius, pill_shape, final_padding_h) = match self.selected_shape {
            BadgeShape::Button => (6.0 * self.badge_size, 0.0, padding_h),
            BadgeShape::OvalBullet => (6.0 * self.badge_size, 1.0, padding_h + total_height * 0.3),
        };

        let text_color = if self.selected_color.uses_dark_text() { 0.0 } else { 1.0 };
        let grad = if is_gradient { 1.0 } else { 0.0 };

        let preview = self.view.view(ids!(content.card.preview_section.preview_container.badge_preview));
        preview.apply_over(cx, live!{
            padding: { left: (final_padding_h), right: (final_padding_h), top: (padding_v), bottom: (padding_v) }
            spacing: (spacing)
            draw_bg: {
                border_radius: (border_radius), pill_shape: (pill_shape), is_gradient: (grad),
                color_r: (c1.0), color_g: (c1.1), color_b: (c1.2),
                color2_r: (c2.0), color2_g: (c2.1), color2_b: (c2.2)
            }
        });

        self.view.label(ids!(content.card.preview_section.preview_container.badge_preview.badge_text))
            .apply_over(cx, live!{
                draw_text: { text_style: { font_size: (font_size) }, text_color_r: (text_color), text_color_g: (text_color), text_color_b: (text_color) }
            });
        self.view.label(ids!(content.card.preview_section.preview_container.badge_preview.badge_text)).set_text(cx, &text);

        self.view.icon(ids!(content.card.preview_section.preview_container.badge_preview.badge_icon))
            .apply_over(cx, live!{ icon_walk: { width: (icon_width), height: (icon_height) } });

        self.view.redraw(cx);
    }

    fn export_badge(&self) {
        let text = self.view.text_input(ids!(content.card.input_section.badge_input)).text();
        let (is_gradient, c1, c2) = self.selected_color.colors();

        let padding_h = 16.0 * self.badge_size;
        let padding_v = 8.0 * self.badge_size;
        let font_size = 14.0 * self.badge_size;
        let logo_width = 110.0 * self.badge_size;
        let logo_height = logo_width * (1035.0 / 6929.0);
        let spacing = 2.0 * self.badge_size;
        let min_text_width = 50.0 * self.badge_size;
        let char_width: f64 = text.chars().map(|c| {
            if c > '\u{2E7F}' { 1.0 } else { 0.6 }  // CJK = full-width, Latin = 0.6
        }).sum();
        let text_width = (char_width * font_size).max(min_text_width);
        let total_height = padding_v * 2.0 + font_size.max(logo_height);

        let (border_radius, final_padding_h) = match self.selected_shape {
            BadgeShape::Button => (6.0 * self.badge_size, padding_h),
            BadgeShape::OvalBullet => (total_height / 2.0, padding_h + total_height * 0.3),
        };
        let total_width = final_padding_h * 2.0 + text_width + spacing + logo_width;

        // Prepare default filename and directory
        let filename = format!("badge_{}.svg", text.to_lowercase().replace(' ', "_"));
        let home_dir = dirs::home_dir().unwrap_or_else(|| std::path::PathBuf::from("."));
        let downloads_dir = home_dir.join("Downloads");
        
        // Open save dialog
        let file_path = rfd::FileDialog::new()
            .set_directory(&downloads_dir)
            .set_file_name(&filename)
            .add_filter("SVG Image", &["svg"])
            .save_file();
        
        let file_path = match file_path {
            Some(path) => path,
            None => {
                println!("Export cancelled");
                return;
            }
        };

        // Generate fill and gradient defs
        let (fill_def, defs) = if is_gradient {
            let grad_id = format!("grad_{}", self.selected_color.id_str());
            (
                format!("fill=\"url(#{})\"", grad_id),
                format!(
                    "<defs><linearGradient id=\"{}\" x1=\"0%\" y1=\"0%\" x2=\"100%\" y2=\"0%\">\
                    <stop offset=\"0%\" style=\"stop-color:rgb({},{},{})\" />\
                    <stop offset=\"100%\" style=\"stop-color:rgb({},{},{})\" />\
                    </linearGradient></defs>",
                    grad_id,
                    (c1.0 * 255.0) as u8, (c1.1 * 255.0) as u8, (c1.2 * 255.0) as u8,
                    (c2.0 * 255.0) as u8, (c2.1 * 255.0) as u8, (c2.2 * 255.0) as u8
                )
            )
        } else {
            (format!("fill=\"rgb({},{},{})\"", (c1.0 * 255.0) as u8, (c1.1 * 255.0) as u8, (c1.2 * 255.0) as u8), String::new())
        };

        let text_fill = if self.selected_color.uses_dark_text() { "black" } else { "white" };
        let logo_x = final_padding_h + text_width + spacing;
        let logo_y = padding_v + (total_height - padding_v * 2.0 - logo_height) / 2.0;
        let logo_scale = logo_width / 6929.0;

        let triangles = "M1476.45,534.162L1761.82,1034.53L1191.08,1034.53L1476.45,534.162ZM285.485,534.162L570.859,1034.53L0.112,1034.53L285.485,534.162ZM1174.57,0.465L1459.94,500.833L889.195,500.833L1174.57,0.465ZM587.119,0.465L872.493,500.833L301.746,500.833L587.119,0.465ZM1174.62,1021.98L889.242,521.613L1459.99,521.613L1174.62,1021.98ZM587.318,1021.98L301.945,521.613L872.691,521.613L587.318,1021.98Z";
        let text_path = "M2067.39,819.156L2170.37,265.318L2292.33,265.318L2282.33,317.302C2330.32,270.316 2373.31,252.321 2438.29,252.321C2515.26,252.321 2558.25,277.314 2585.24,338.296C2641.23,278.314 2700.21,252.321 2778.19,252.321C2865.16,252.321 2929.14,286.311 2953.14,345.294C2961.14,366.288 2965.13,392.281 2965.13,422.272C2965.13,445.265 2962.13,471.258 2957.14,499.25L2898.15,819.156L2765.19,819.156L2821.18,515.245C2825.17,492.252 2828.17,473.257 2828.17,457.262C2828.17,434.268 2824.18,418.273 2815.18,406.277C2801.18,385.283 2775.19,374.286 2743.2,374.286C2700.21,374.286 2663.22,394.28 2638.23,430.27C2621.23,455.262 2611.24,486.253 2600.24,546.236L2549.25,819.156L2416.29,819.156L2472.28,515.245C2476.28,492.252 2479.28,473.257 2479.28,457.262C2479.28,435.268 2475.28,419.273 2467.28,407.276C2453.28,386.282 2425.29,374.286 2391.3,374.286C2344.31,374.286 2307.33,395.28 2284.33,434.268C2271.34,456.262 2261.34,493.251 2251.34,546.236L2200.36,819.156L2067.39,819.156ZM3665.93,265.318L3562.96,819.156L3440.99,819.156L3453.99,747.177C3390.01,808.16 3333.03,832.153 3255.05,832.153C3114.09,832.153 3023.12,740.179 3023.12,605.219C3023.12,585.225 3025.12,565.23 3029.12,544.236C3060.11,375.286 3201.07,252.321 3365.02,252.321C3444.99,252.321 3494.98,278.314 3529.97,339.296L3543.97,265.318L3665.93,265.318ZM3354.02,374.286C3261.05,374.286 3181.07,447.265 3162.08,547.236C3160.08,559.232 3159.08,571.229 3159.08,582.225C3159.08,659.203 3211.06,710.188 3296.04,710.188C3392.01,710.188 3469.99,643.208 3487.98,544.236C3489.98,531.24 3491.98,519.244 3491.98,507.247C3491.98,427.27 3438,374.286 3354.02,374.286ZM3670.93,819.156L3807.89,80.371L3940.85,80.371L3857.87,526.242L4083.81,265.318L4242.76,265.318L3993.83,536.239L4171.78,819.156L3992.84,819.156L3851.88,560.232L3803.89,819.156L3670.93,819.156ZM4774.61,601.22L4345.73,601.22C4349.73,668.2 4399.72,710.188 4478.69,710.188C4533.68,710.188 4569.67,695.193 4610.65,655.204L4755.61,655.204C4741.62,683.196 4723.62,706.189 4697.63,732.182C4626.65,800.162 4550.67,832.153 4459.7,832.153C4309.74,832.153 4207.77,733.181 4207.77,597.221C4207.77,580.226 4209.77,562.231 4212.77,544.236C4242.76,381.284 4395.72,252.321 4558.67,252.321C4702.63,252.321 4795.6,348.293 4795.6,487.253C4795.6,507.247 4793.6,528.241 4789.6,550.235C4785.6,570.229 4782.61,582.225 4774.61,601.22ZM4363.73,484.254L4670.64,484.254C4666.64,413.275 4619.65,374.286 4537.68,374.286C4458.7,374.286 4397.72,412.275 4363.73,484.254ZM4787.6,1004.1L4924.56,265.318L5046.53,265.318L5034.53,330.299C5086.52,279.313 5155.5,252.321 5230.48,252.321C5370.43,252.321 5459.41,344.295 5459.41,478.256C5459.41,498.25 5457.41,519.244 5453.41,540.238C5422.42,708.189 5282.46,832.153 5122.51,832.153C5054.53,832.153 5007.54,812.158 4964.55,767.172L4920.57,1004.1L4787.6,1004.1ZM5187.49,374.286C5097.51,374.286 5015.54,447.265 4997.54,544.236C4995.54,555.233 4994.54,566.23 4994.54,577.227C4994.54,654.204 5048.53,710.188 5129.5,710.188C5218.48,710.188 5301.45,637.209 5318.45,543.237C5320.45,531.24 5322.45,518.244 5322.45,507.247C5322.45,429.27 5269.46,374.286 5187.49,374.286ZM6145.21,265.318L6042.24,819.156L5920.27,819.156L5933.27,747.177C5869.29,808.16 5812.31,832.153 5734.33,832.153C5593.37,832.153 5502.4,740.179 5502.4,605.219C5502.4,585.225 5504.4,565.23 5508.39,544.236C5539.39,375.286 5680.34,252.321 5844.3,252.321C5924.27,252.321 5974.26,278.314 6009.25,339.296L6023.24,265.318L6145.21,265.318ZM5833.3,374.286C5740.33,374.286 5660.35,447.265 5641.36,547.236C5639.36,559.232 5638.36,571.229 5638.36,582.225C5638.36,659.203 5690.34,710.188 5775.32,710.188C5871.29,710.188 5949.27,643.208 5967.26,544.236C5969.26,531.24 5971.26,519.244 5971.26,507.247C5971.26,427.27 5917.28,374.286 5833.3,374.286ZM6844.01,80.371L6707.05,819.156L6585.08,819.156L6598.08,747.177C6533.1,807.16 6475.11,832.153 6400.13,832.153C6262.17,832.153 6170.2,735.181 6170.2,600.22C6170.2,581.226 6172.2,561.231 6176.2,541.237C6207.19,375.286 6352.15,245.323 6507.1,245.323C6577.08,245.323 6637.07,271.316 6668.06,314.303L6711.04,80.371L6844.01,80.371ZM6502.11,367.288C6412.13,367.288 6328.15,441.266 6310.16,537.238C6308.16,549.235 6307.16,560.232 6307.16,571.229C6307.16,651.205 6362.15,710.188 6443.12,710.188C6533.1,710.188 6618.07,635.21 6636.07,540.238C6638.07,527.241 6639.07,515.245 6639.07,503.248C6639.07,422.272 6586.08,367.288 6502.11,367.288Z";

        let svg = format!(
            "<svg width=\"{:.0}\" height=\"{:.0}\" xmlns=\"http://www.w3.org/2000/svg\">\n\
            {}\n\
            <rect width=\"100%\" height=\"100%\" rx=\"{:.1}\" ry=\"{:.1}\" {}/>\n\
            <text x=\"{:.1}\" y=\"{:.1}\" font-family=\"Arial, sans-serif\" font-size=\"{:.1}px\" font-weight=\"600\" fill=\"{}\" dominant-baseline=\"middle\">{}</text>\n\
            <g transform=\"translate({:.1}, {:.1}) scale({})\">\n\
              <g transform=\"matrix(0.980383,0,0,1,0,0)\"><g transform=\"matrix(1.02001,0,0,1,-55.1949,-304.466)\"><g transform=\"matrix(1,0,0,1,54.1122,304.466)\">\n\
                <path d=\"{}\" fill=\"#F97316\"/>\n\
                <path d=\"{}\" fill=\"white\"/>\n\
              </g></g></g>\n\
            </g>\n\
            </svg>",
            total_width, total_height, defs, border_radius, border_radius, fill_def,
            final_padding_h, total_height / 2.0 + font_size * 0.1, font_size, text_fill, text,
            logo_x, logo_y, logo_scale, triangles, text_path
        );

        match std::fs::write(&file_path, svg) {
            Ok(_) => println!("Badge exported to: {}", file_path.display()),
            Err(e) => eprintln!("Failed to export badge: {}", e),
        }
    }
}

app_main!(App);

fn main() {
    app_main();
}
